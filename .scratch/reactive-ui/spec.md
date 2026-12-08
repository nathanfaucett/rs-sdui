## Problem Statement

The current `sdui` crate enforces a **static template evaluated once at mount** with **no `updateComponents` emission**. Developers must express conditional rendering via `@accessibility.hidden` (CSS-based), which keeps all branches in the mounted A2UI component tree. This prevents Solid/Svelte-style DX where control-flow components (`Show`, `For`, `Switch`) unmount inactive branches and re-render precisely on signal changes. The goal is a **new crate** that compiles `#[component] async fn … -> Template` into fine-grained, signal-driven component instances that emit standard A2UI `UpdateComponents` / `UpdateDataModel` messages, without protocol changes or custom catalog components, and with first-class async support.

## Solution

Introduce two crates:

- `reactive-ui`: core reactive primitives (`Signal<T>`, `Derived<T>`, `effect`), `ComponentBuilder` trait, `Template`/`ComponentNode` virtual tree, `Renderer` pure function, and `Transport` adapter layer.
- `reactive-ui-macro`: `#[component]` and `#[function]` macros generating the builder structs and handler registrations.

Existing catalog-generated builders (`ColumnBuilder`, `ButtonBuilder`, etc.) will implement `ComponentBuilder`. Control-flow components (`Show`, `For`, `Switch`) become ordinary `#[component]` functions using these primitives—no special renderer or catalog support required. The system is **async-first**: component setup runs once as a future; updates are synchronous message emission. A2UI renderer is a pure `render(input) -> output` translator; WebSocket / SharedWorker / in-memory transports connect renderers without owning them.

## User Stories

1. As a Rust app author, I want to write `#[component] async fn Counter() -> Template { let c = Signal::new(0); Column::new((Text::new(c.map(...)), Button::new("+").on_click(move || c.update(|x| *x+=1)))) }` and have it mount once, then update only the `Text` node on click, without re-evaluating the whole tree.
2. As a Rust app author, I want `Show::new(flag).then(|| PanelA()).else_(|| PanelB())` to emit `UpdateComponents` that swap the mounted child list, so inactive branches are truly absent from the A2UI tree (not just CSS-hidden).
3. As a Rust app author, I want `For::new(items, |item| ItemView(item))` to perform keyed diff on `item.id()` and emit minimal add/move/remove `UpdateComponents`.
4. As a Rust app author, I want `#[function(catalog="server")] async fn save(data: Payload) -> Result` to be callable from a button via standard A2UI `CallAgentFunction` with typed args and automatic correlation handling.
5. As a Rust app author, I want the same component code to run unchanged against:
   - an in-memory renderer (tests),
   - a WebSocket transport to a server A2UI agent,
   - a generic DOM renderer for standalone WASM.
6. As a server operator, I want `#[function]` handlers to be collected at mount (no global inventory), injected with `FunctionContext { surface_id, call_id, cancel: CancellationToken, app_ctx: C }`, and integrated with the existing `sdui-a2a` session/recovery contract.
7. As a test writer, I want a single integration seam—`ReactiveInstance::update(new_state) -> RenderOutput` over an in-memory A2UI renderer + transport loop—that exercises mount, conditional branches, async functions, signal-driven updates, and snapshot recovery.
8. As a maintainer, I want **zero protocol extensions** and **no new catalog component types**; all conditional rendering is achieved via compiled `UpdateComponents` that swap `ChildList::Template` references.

## Implementation Decisions

### Crate Structure

```
crates/
  a2ui/               // unchanged protocol types
  sdui-codegen/       // generates reactive builders implementing ComponentBuilder
  reactive-ui/        // core runtime
    src/
      signal.rs       // Signal<T>, Derived<T>, effect, ReadSignal
      builder.rs      // ComponentBuilder trait, ComponentNode, ComponentMessage, IdAssignment
      template.rs     // Template = Pin<Box<dyn Future<Output=ComponentNode>>>
      renderer.rs     // Renderer trait (pure function), RenderInput/Output
      transport.rs    // Transport trait, InMemoryTransport, WsTransport
      function.rs     // FunctionHandler, FunctionContext, FunctionRegistry
      component.rs    // ComponentInstance, reactive update loop
      macros.rs       // re-exports #[component], #[function]
  reactive-ui-macro/  // proc-macro crate
  reactive-ui-a2ui/   // A2UI renderer implementation
  reactive-ui-dom/    // Generic DOM renderer (wasm32)
```

### Core Types (No `dyn` Where Practical)

- `ComponentNode<R: Reactive>`: pure virtual node, **no `id` field**.
- `IdAssignment`: compiler/renderer assigns deterministic `RenderId`s during mount from static component path + slot keys.
- `ComponentMessage`: `UpdateProps { component_id: RenderId, props: Value }`, `AddChild/RemoveChild/ReplaceChild/MoveChild`, `UpdateData { path, value }`, `CallFunction { correlation_id, call }`, `FunctionResponse`.
- `Signal<T>` / `Derived<T>` / `ReadSignal<T>`: thread-safe on native + WASM via existing `MaybeSend/MaybeSync`; subscription uses `Box<dyn Fn(T)>` only at boundary.
- `Template = Pin<Box<dyn Future<Output=ComponentNode> + Send>>` — async setup once per instance.

### Renderer / Transport Separation

```
Renderer (pure):   RenderInput { messages, assignment } -> RenderOutput { messages, assignment }
Transport:         connects two Renderers (local <-> remote) via async loop
```

No renderer owns a transport. `A2uiRenderer` implements `Renderer` by translating `ComponentMessage` ↔ standard A2UI messages (`UpdateComponents`, `UpdateDataModel`, `CallAgentFunction`, `AgentFunctionResponse`). `WsTransport` implements `Transport` by serializing `TransportMessage::Update(Vec<ComponentMessage>)` to WebSocket frames.

### ComponentBuilder Trait (Implemented by Catalog Builders + `#[component]`)

```rust
trait ComponentBuilder {
    type Props: Clone + Send + Sync;
    type State: Send + Sync;
    fn create_state(&self, props: &Self::Props) -> Self::State;
    fn build(&self, props: &Self::Props, state: &Self::State) -> ComponentNode;
    fn update(&self, props: &Self::Props, state: &mut Self::State, assignment: &IdAssignment) -> Vec<ComponentMessage>;
}
```

Generated catalog builders (from `sdui-codegen`) implement this. `#[component]` macro generates a builder whose `build` returns the component's virtual node, `update` performs fine-grained diff based on tracked signal reads.

### Control Flow as Ordinary Components

```rust
#[component] async fn Show(props: ShowProps) -> Template { … }
#[component] async fn For<Item, Key>(props: ForProps<Item, Key>) -> Template { … }
```

`Show` tracks `props.when` signal; on change emits `ReplaceChild` swapping `thenTemplate`/`elseTemplate` (both `ChildTemplate` with separate component IDs). `For` keyed-diffs `props.items` via `props.key` and emits `AddChild`/`RemoveChild`/`MoveChild`. No special renderer logic—just `UpdateComponents` messages.

### Function Calls

```rust
#[function(catalog = "server")] async fn save_count(ctx: C, value: i32) -> Result { … }
```

Macro generates `FunctionHandler` with typed `Input` (deserialized from `FunctionCall.args`), `Output` serialized to `FunctionResult`, and `FunctionContext { surface_id, call_id, cancel, app_ctx }`. Handlers collected at mount into a `FunctionRegistry` (no global `inventory`). `Button::new("Save").action(FunctionCallBuilder::new("saveCount").arg("value", c.get()))` renders standard A2UI `action: { functionCall: … }`. Client/server correlation via `functionCallId` handled by runtime.

### A2UI Renderer Details

- Mount: `build_tree(root) -> (Vec<Component>, IdAssignment)` creates deterministic A2UI component IDs from `IdAssignment`. Reactive bindings (`Signal` paths) become `@path` in component props; renderer subscribes and emits `UpdateDataModel`.
- Update: `ComponentMessage::UpdateProps` -> `UpdateComponents`; `AddChild` -> new component + parent `children` list update; `ReplaceChild` -> parent `children` swap + old component orphaned (allowed because strict validation `allowOrphanComponents: true` for conditional apps).
- Function calls: `CallFunction` -> `CallAgentFunction`; registry executes handler, returns `FunctionResult`, renderer emits `AgentFunctionResponse`.
- Snapshots: `ComponentInstance::snapshot()` rebuilds `CreateSurface` from current `IdAssignment` + signal values (no template re-evaluation).

### Signal Ownership & Updates

- `Signal<T>` owned by component instance (`State` struct). Cloning a signal gives a handle to the same cell.
- Reads inside `build`/`Derived`/`effect` register dependency; reads outside do not.
- `set/update` marks dependents dirty, schedules a **micro-task flush** that calls `ComponentInstance::update` for affected components only.
- No hooks; `effect` registers cleanup on unmount.

### Async Semantics

- `#[component] async fn …` runs **once** at instance creation; `await` delays initial mount.
- Subsequent updates are **synchronous** message emission (no `await` in `update`).
- Async re-fetch on prop change expressed via `effect` that spawns a task and updates a signal on completion (cancellation via `effect` cleanup).
- No implicit `Suspense`/loading states; parent mount awaits child template future.

### Compatibility & Migration

- `sdui` high-level static application runtime (`Application`, `MountedApplication`, `ViewScope`) is **retired** in this change. All existing examples (`apps/todo`, `apps/browser-example`) migrate to `reactive-ui`.
- `sdui-codegen` switches to emit `ComponentBuilder` impls for `reactive-ui` (old `Element`/`ViewScope` output removed).
- `a2ui-a2a` server contract unchanged; `SessionStore::restore` calls new `ReactiveInstance::restore` which rebuilds component tree from snapshot.

## Testing Decisions

### Single Highest-Level Seam

`ReactiveInstance::update(new_state: &State) -> Result<RenderOutput, Error>`

In tests: `InMemoryRenderer(A2uiRenderer) + InMemoryTransport` loop.
Feeds simulated client messages (function calls, signal updates) and asserts:

- Mount produces correct `createSurface` + deterministic IDs.
- `Show` toggles branch via `UpdateComponents` swap.
- `For` keyed diff produces minimal add/move/remove.
- Async `#[function]` executes, returns correlated response.
- Snapshot round-trip rebuilds identical tree.

All integration tests use this seam; unit tests cover `Signal`/`Derived`/`effect` in isolation.

### Prior Art

- `crates/sdui/tests/app.rs` (static mount/snapshot invariants).
- `crates/sdui/tests/app/commands.rs` (function call correlation).
- `packages/web` transport contract (inbound/outbound message streams).

### Good Test Properties

- Only external behavior: messages on wire, final data model, component IDs deterministic.
- No implementation-detail assertions (internal signal graph, assignment structure).

## Out of Scope

- Protocol version bump or new `ChildList` variants.
- New catalog component types (`ShowView`, `ForView`, etc.)—control flow is user-land.
- Global function registry (`inventory`); registry built per-mount.
- `sdui` static runtime preservation (retired, not dual-implemented).
- Durable session/task stores (reuse existing `a2ui-a2a` traits).
- Reactivity devtools / time-travel debugging.

## Further Notes

- The `#[component]` macro is the **only** user-facing API for component definition; no `Template`/`Element` construction by hand.
- `reactive-ui-dom` uses the same `ComponentBuilder` trait; DOM mutations replace `UpdateComponents` translation.
- `FunctionContext` is generic over `C: Send + Sync`; `a2ui-a2a` supplies `Session`/`Agent` via adapter.
- Strict A2UI validation (`allowOrphanComponents: false`) is relaxed for apps using conditional rendering; controlled via renderer option.

Status: ready-for-agent
