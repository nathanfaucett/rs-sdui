# `sdui` application guide

This guide covers the detailed `sdui` application contracts. See the [workspace quick start](../../README.md#application-quick-start) for a complete counter example and catalog generation setup.

## State and view templates

Derive `A2uiData` on state, nested structs, and scalar enums. Structs provide `Type::paths()` for low-level authoring; enums act as scalar fields. Application views instead receive `ViewScope<S>` and call `scope.paths()`. Generated bindings follow Serde names, and removed Rust fields fail at compile time. Collection fields use `.index(index)`. The derive follows Serde `rename`, `rename_all`, `flatten`, `skip`, and `skip_serializing`. It currently accepts named, non-generic structs and enums. Use scoped typed paths throughout application views. Reserve `DataBinding::new` for explicit advanced or wire-level protocol code.

A generated struct path is also a typed `StateSlot<Root, Field>`. Its `read(&Root)` and `replace(&mut Root, Field)` methods access the selected Rust field, while conversion to `DataBinding` retains the serialized JSON Pointer. Root and field types are part of the slot type, so incompatible parent and child types fail during compilation. Slots select static named struct fields, including fields nested beneath other static fields. Collection item paths and optional paths remain valid bindings, but they are not dynamic inline slots.

An unmounted `Application` owns initial state, a catalog, and a state-independent view template. Its view receives a typed scope with application paths and composition metadata, but no current state, surface ID, or component ID. State must implement `Serialize` and produce a JSON object. Use `#[serde(skip)]` for clients or other non-data fields.

The mount caller owns surface identity and passes it to `Application::mount(surface_id)`. Mount consumes the definition and evaluates the template once. It generates deterministic, unique, UAX #31-compatible component IDs from unambiguous child keys where available and child indices otherwise, discovers bindings, validates the complete surface, and returns a `MountedApplication` with its initial `createSurface` message. The reserved A2UI `root` component ID is a mount implementation detail, not application-selected surface identity. Later commands and snapshots reuse the fixed components without evaluating the template again. Command registration never depends on these component IDs.

Static component definitions do not make the rendered interface static. Typed bindings and standard expressions and functions support changing text and values, validation, formatting, and visibility. `Template` supports data-bound list membership. These features change renderer-evaluated data, not the mounted component tree.

Component functions can return a concrete generated type, `impl Into<Element>`, or `Element` when composition needs type erasure. Tuples hold heterogeneous children. Arrays and `Vec` hold homogeneous children. `Children` can also collect an iterator of generated or erased views. No component macro is required.

Use `Template` for a data-bound child list. It accepts a typed collection path and an item-view callback. The callback receives the item's generated path type with a relative collection scope. SDUI generates the disconnected template ID, emits the standard `{componentId, path}` child list, and retains template event handlers:

```rust
use sdui::{Template, ViewScope};

fn view(scope: ViewScope<State>) -> Element {
    List::new(Template::new(scope.paths().todos(), |todo| {
        Text::new(todo.title())
    }))
    .into()
}
```

Typed paths also work in checks, command arguments, and action context. For formatting functions, use `FormatTemplate` placeholders instead of writing serialized paths. Placeholder replacement also applies inside nested expressions:

```rust
let remaining = scope.paths().summary().remaining();
let label = basic::functions::format_string(
    FormatTemplate::new("${remaining} ${pluralize(value:${remaining},one:'task',other:'tasks')}")
        .path("remaining", remaining),
);
```

## Inline applications

`Application<Child>::inline` places an application's native components and commands in the nearest parent surface. Pass the generated slot for a static named parent field:

```rust,ignore
#[derive(A2uiData, Serialize)]
struct Dashboard {
    left: Counter,
    right: Counter,
}

fn dashboard_view(scope: ViewScope<Dashboard>) -> Element {
    let paths = scope.paths();
    Column::new((
        counter_application().inline(paths.left()),
        counter_application().inline(paths.right()),
    ))
    .into()
}
```

Inline composition creates no child surface and needs no `ApplicationHost`. The two children have distinct deterministic component IDs, data prefixes, and application command catalog IDs derived from their full escaped slot paths. Nested inline composition uses the complete static path. Each child component retains its own component catalog, including when its parent uses another default catalog.

The selected parent field owns the initial child value. The child application's standalone initial value is discarded during inline composition; it is not mounted or merged. Construct parent state with the child's public initial-state value when reuse is wanted. Mount, snapshots, messages, and close therefore continue to operate on one complete parent surface and data model.

The inline view receives the selected scope directly. Absolute bindings, command arguments, validation rules, action context, and formatting placeholders use that scope before standard component JSON is constructed. Official Basic and other renderer-function catalog IDs remain unscoped. Only application command catalogs receive instance identities.

Child pure transitions and effects read and replace only their selected parent field. Rendered calls and direct component-free calls use the same definitions collected by catalog export and mount. The runtime validates and serializes the candidate complete parent state before committing its surface model or emitting updates. Child transition failures, effect failures, child serialization failures, and parent serialization failures restore the complete previous parent state and emit only the correlated standard error. Completed external effects still cannot be rolled back.

Initial inline support is limited to static named struct fields and composition beneath those fields. It does not select map entries, generate per-item command catalogs, or inline dynamic collections. Ordinary `Template` list membership remains available for data-bound views, but it does not create inline application instances.

## Embedded applications

`Application<Child>::embed` mounts an application as an independent canonical child surface and places an `ApplicationHost` declaration in the parent view:

```rust,ignore
fn dashboard_view(_scope: ViewScope<Dashboard>) -> Element {
    Column::new((
        counter_application().embed("left"),
        counter_application().embed("right"),
    ))
    .into()
}
```

Unlike inline composition, embedding retains the child application's own initial state, command registry, data model, and lifecycle. Embedded state must implement `Clone`, so one application definition can mount independent instances. The two counters above mount independent surfaces. A static embed name is escaped and appended to the enclosing surface ID, producing `main/left` and `main/right` beneath a `main` parent. Names inside inline views also include their deterministic inline scope. Empty names and duplicate derived IDs fail mount without returning partial hierarchy messages.

Mount and `snapshot()` return standard `createSurface` messages in deterministic parent-before-child order for the complete live hierarchy. `handle_message()` routes standard calls by `surfaceId`; child updates and correlated responses retain their child identity. Parent commands cannot read or mutate embedded child state. `close()` consumes the complete hierarchy and emits `deleteSurface` for descendants before parents.

`export_catalogs()` and `catalog_documents()` recursively aggregate application command declarations. Identical documents are delivered once in deterministic catalog-ID order. Conflicting documents for one ID fail export or mount before any hierarchy messages are returned. Static embedding does not reconcile child additions, removals, or reordering after mount.

Use a typed item string path inside `Template` for a dynamic embedded collection:

```rust,ignore
List::new(Template::new(scope.paths().instances(), |instance| {
    counter_application().embed(instance.id())
}))
```

The parent owns only child configuration, never embedded state. Each declaration mounts one application type for every item. Dynamic identities must be non-empty and cannot contain `~` or `/`; this keeps the standard dynamic-string host target identical to the derived child surface ID. Duplicate or invalid identities fail without partial changes. Adding an identity mounts fresh child state, removing one disposes its hierarchy, changing one is removal plus addition, and reordering preserves every mounted child. New children mount before any live child is changed, so a failure restores the previous parent state and all existing children. Successful mixed commands emit child deletions first, parent data updates second, child creations third, and the correlated response last. Snapshots contain every live child once in deterministic mounted order.

`ApplicationHost` is an SDUI-owned, versioned, spec-compliant custom component. Its `targetSurfaceId` is a string or dynamic string, not a same-surface component reference. The catalog does not declare `Surface`; every application root remains the canonical surface created by `createSurface`. Use the separate Svelte package `@sdui/a2ui-svelte-application-host` to resolve child surfaces through the existing official processor and base surface renderer.

## Remote embedded applications

`RemoteApplication` declares remote execution without pretending to own local Rust state. Supply application and backend keys, then set session and desired connectivity from literals or typed paths. `embed` selects the canonical surface ID inside the remote processor and emits the same `ApplicationHost` component as local embedding:

```rust,ignore
RemoteApplication::new("todo", paths.backend())
    .session(paths.session())
    .online(paths.online())
    .on_status(SetConnectionStatus::handler(update_status).call(""))
    .embed("main")
```

The generic host resolves the backend through a registered factory and owns a fresh processor and connection for each remote session. It recreates those resources when application, backend, session, target, or desired connectivity changes. The remote backend supplies catalog declarations before surfaces and retains all command implementations. No Rust callback crosses the transport.

The optional status command receives the observed `status` string as an ordinary surface-addressed agent function call. Its declared catalog and handler are collected like any other view command, including inline command scoping. Desired connectivity stays in the `online` property and is distinct from observed status. Remote persistence, authentication, retry policy, and cross-runtime transactions remain application-owned.

## Standard events and command effects

`Event::context` keeps standard A2UI expressions and data bindings in JSON. The official renderer evaluates them before sending the action. `Event` and `ActionMessage` remain low-level protocol types for producers, processors, and transports. A high-level `Application` does not attach Rust transitions to source component IDs. Its `handle_message` boundary accepts standard event envelopes without changing state or emitting messages.

Use a Rust command's `handler` for pure transitions and `effect_handler` for asynchronous effects. An effect returns `Effect<S>`, which owns a future that returns the next state. The workspace does not provide an HTTP client or a `Client` type; those belong to the application. Capture an application-owned client or its `Arc` in the command effect callback.

The callback and future are Rust-only. A2UI JSON contains the standard function call, not the I/O operation. `handle_message()` awaits the selected command, validates and serializes the next state, then commits it without evaluating the template or changing components. Native effects are `Send`; WASM effects are local. `handle_message()` does not spawn work or select an executor. Choose Tokio, another executor, a local WASM task, or direct `.await` in the application.

## Complete JSON tree

Serialize the messages returned by `mount()` to inspect the entire UI:

```rust
let complete_a2ui_json = serde_json::to_string_pretty(&initial_messages)?;
```

A2UI represents the tree as a flat component list with generated ID references. For the [counter example](../../README.md#application-quick-start), the initial message is:

```json
[
  {
    "version": "1.0",
    "createSurface": {
      "surfaceId": "counter",
      "catalogId": "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json",
      "components": [
        {
          "id": "root",
          "component": "Column",
          "children": ["root_i0", "root_i1"]
        },
        {
          "id": "root_i0",
          "component": "Text",
          "text": { "@path": "/value" }
        },
        {
          "id": "root_i1",
          "component": "Button",
          "child": "root_i1_k5_child",
          "action": {
            "functionCall": {
              "@call": "increment",
              "catalogId": "counter:commands",
              "args": { "amount": 1 }
            }
          }
        },
        { "id": "root_i1_k5_child", "component": "Text", "text": "Increment" }
      ],
      "dataModel": { "value": 0 }
    }
  }
]
```

The complete visual tree and state are JSON. Registered Rust transitions and I/O callbacks are application behavior and intentionally have no A2UI JSON representation. Catalog declarations describe their callable names and arguments. The exact multi-component wire shape is also asserted in `crates/sdui/tests/static_mount.rs`.

## Emission and state rules

- `Application::mount(surface_id)` validates the complete template and emits one `createSurface` per live surface, parent before child. The root uses the exact caller-supplied surface ID. Serialize the returned messages directly to a file, stream, or transport.
- `snapshot()` returns a message array containing every live surface parent before child. It clones fixed components and current data without evaluating templates, replaying commands, or changing lifecycle state.
- `handle_message()` executes a registered catalog command independently of source components. Validation, transition, effect, and state-serialization failures roll back Rust state without changing components or command registration. External side effects cannot roll back.
- Changed state emits only path-scoped `updateDataModel` messages. Arrays and scalar values update at their exact paths. A successful command emits its correlated empty `agentFunctionResponse` after those updates.
- Removing an object key replaces the smallest parent object because A2UI has no key-deletion message. Other changes do not send the root model.
- Bound paths are refreshed after each completed command. A2UI inputs can change renderer-local data without notifying Rust, so these small updates restore application-owned values.
- Unchanged, unbound state emits no data-model messages; its command still returns a success response.
- Application commands never emit `updateComponents`, including list-membership and visibility changes. Snapshots retain byte-equivalent component definitions.
- `handle_message()` accepts the complete standard renderer-to-agent union and routes calls to the addressed surface. Wrong-surface or unknown commands return correlated standard errors. Standard events, stale renderer-function responses, and renderer errors return no messages and do not change application state.
- `close()` consumes the mounted hierarchy and emits `deleteSurface` for descendants before the mount-selected root. Mount a fresh `Application` to materialize another hierarchy.

The unmounted `Application` owns no surface ID. Each `MountedApplication` owns the root surface ID supplied by its mount caller, its live embedded children, and the recursively aggregated command catalogs. Use separate mounted instances with unique root surface IDs for independent hierarchies. Renderers and transport adapters consume surface identities from standard messages; they do not rewrite or independently generate them. Capture clients and other external resources in command/effect callbacks instead of storing them in cloned UI state.

Use `sdui::function::RendererMessageProcessor` when an agent also needs general function RPC and pending renderer-call correlation. The application runtime does not evaluate expressions.

The low-level `a2ui` crate and standard processors and transports retain full `Event`, action, and `UpdateComponents` support for protocol code. Those wire capabilities are distinct from high-level static application authoring: `MountedApplication` never emits component updates after mount and has no source-component-keyed transition registry.

## Catalog functions

Generated function builders have typed required arguments, typed fluent optional arguments, and conversions based on `returnType`, `allowedCallers`, and `requiresUserActivation`:

```rust
use a2ui::CheckRule;
use crate::generated::basic::{self, Button, Text};

let price = Text::new(
    basic::functions::format_currency("USD", Booking::paths().price())
        .decimals(2)
        .grouping(true),
);
let required = CheckRule::new(basic::functions::required(Booking::paths().price()));
let help = Button::new(
    Text::new("Documentation"),
    basic::functions::open_url("https://a2ui.org/"),
);
```

Use renderer functions for formatting, checks, and local actions. Use the catalog commands below for authoritative behavior independent of elements. Other agent functions remain available for discrete backend operations without an LLM turn.

The optional `sdui::function` module validates complete function calls offline against the official common schema and each catalog. `AgentFunctions::register` deserializes resolved arguments into a Rust type and validates the return JSON. `RendererFunctionCalls` correlates `functionCallId`, validates results, and supports optional timeouts, explicit cancellation, surface cancellation, and disposal. No executor or transport is selected.

```rust,ignore
let catalogs = sdui::function::CatalogSet::from_json(catalog_json)?;
let mut processor = sdui::function::RendererMessageProcessor::new(catalogs);
processor.agent_functions_mut().register(
    catalog_id,
    "checkInventory",
    |args: InventoryArgs, context| async move {
        check_inventory(args, context).await
    },
)?;

match processor.process(renderer_message).await {
    sdui::function::Dispatch::Handled(messages) => send(messages),
    sdui::function::Dispatch::Unhandled(message) => {
        send(app.handle_message(message).await?);
    }
}
```

Complex catalog schema shapes without a small safe Rust mapping accept `serde_json::Value`; the generator does not invent replacement semantics. Generated conversions respect the declared return type, caller permissions, and user-activation requirements. Raw `FunctionCall` remains the low-level escape hatch. Multiple catalogs can be used on one surface with the standard `@catalogId` and `catalogId` fields.

Every generated component builder attaches its source catalog ID and document. Surface construction removes `@catalogId` only when it matches the surface's default `catalogId`; components from other catalogs retain their explicit ID. Component-only catalogs, including a catalog with only `Container`, need no command or function declarations.

### Rust-defined view commands

Define application commands in Rust with `Command`. A shared `CatalogDefinition` owns the catalog ID and title. Argument structs follow Serde names and support strings, numbers, booleans, optional fields, empty arguments, and scalar enums derived with `CommandValue`. Rust documentation supplies command and argument descriptions.

Create one reusable handler beside the view and use its typed `.call(...)` builder for each action. Required fields are call parameters; `Option` fields are fluent setters. String, number, and Boolean parameters accept the corresponding A2UI dynamic values. Use `effect_handler` for an asynchronous `Effect<S>`. Handler clones share registration identity; different handlers for the same catalog function fail collection.

```rust,ignore
const COMMANDS: CatalogDefinition =
    CatalogDefinition::new("counter:commands", "Counter commands");

/// Increments the counter.
#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct Increment {
    amount: i64,
}

fn view(_scope: ViewScope<Counter>) -> Element {
    let increment = Increment::handler(|state: &Counter, args: Increment| Counter {
        count: state.count + args.amount,
    });
    Button::new(Text::new("Increment"), increment.call(1)).into()
}

let application = Application::new(basic::CATALOG_ID, Counter::default(), view);
let catalog_json_values = application.export_catalogs()?;
let (mounted, initial_messages) = application.mount("counter")?;
```

The existing view walk collects handlers from actions, nested children, and disconnected list templates. Mount installs the collected registry. Direct `callAgentFunction` messages and rendered calls therefore share behavior without central registration. Use `.command(handler)` on any element to declare a headless command with no button action. Neither operation serializes Rust callbacks.

`export_catalogs()` uses the same view walk without mounting a surface. It collects source documents from generated component builders, embedded application hosts, and Rust command declarations. It recursively deduplicates documents and returns them in deterministic order as standard schema-only A2UI v1.0 catalog JSON values. `MountedApplication::catalog_documents()` exposes the same documents after mount. Hosts can send them during connection bootstrap so generic clients can register schemas before the first surface. Rust remains the source of command truth; no checked-in application command JSON is required.

Calls are validated against the collected catalog and deserialized into the Rust argument type before the transition runs. A successful command commits the next state, emits path-scoped `updateDataModel` messages, and then emits its correlated `agentFunctionResponse` with `value: null`. `state()` and `snapshot()` expose the committed state. Validation, transition, effect, and next-state serialization failures emit no updates, preserve the previous state, and return a correlated standard function error.

The renderer sends a view action as a standard `callAgentFunction`; a native caller can send the same message without a source component. Pass the complete standard renderer-to-agent union to `MountedApplication::handle_message`. Standard event envelopes remain valid but execute no high-level transition.

`handle_message` borrows the mounted application mutably for the complete call, so direct callers serialize command execution within that session. Session transports must preserve their existing per-session queues. Commands are not retried. State commits are atomic, but completed external effects cannot be rolled back when a later step fails. These rules add no message fields, retries, custom envelopes, or renderer requirements.

## Author a surface without the runtime

```rust
use a2ui::Event;
use crate::generated::basic::{self, Button, Column, Text};
use sdui::{A2uiData, SurfaceExt};
use serde::Serialize;

#[derive(A2uiData, Serialize)]
struct Form {
    name: String,
}

#[derive(A2uiData, Serialize)]
struct State {
    form: Form,
}

let message = basic::surface("main").root(Column::new((
    Text::new("A2UI from Rust"),
    Button::new(
        Text::new("Submit"),
        Event::new("submit").context("name", State::paths().form().name()),
    ),
)));

let standard_a2ui_json = serde_json::to_value(message.into_message())?;
```

The result is a standard `createSurface` message with `version: "1.0"`. This low-level API can also construct standard `UpdateComponents` messages for protocol producers. It is separate from the high-level static `Application` template lifecycle.
