# Migration from the static sdui runtime to reactive-ui

The static `sdui` runtime is retired. This guide maps the old API to the new
one so existing applications move to `reactive-ui`.

## Crates

| Retired                        | Replacement                                      |
| ------------------------------ | ------------------------------------------------ |
| `sdui` application runtime     | `reactive-ui` + `reactive-ui-a2ui`               |
| `sdui-derive` macros           | `reactive-ui-macro`                              |
| `sdui-codegen` static builders | `sdui-codegen` reactive `ComponentBuilder` impls |
| `sdui::function`               | unchanged: catalog and RPC stay in `sdui`        |

## Components

```rust
// Old: a static view function evaluated once at mount.
Application::new(v1::CATALOG_ID, state, TodoApp::view)

// New: an async component function built once and updated per signal.
#[component]
async fn TodoApp(props: TodoProps) -> Template {
    let app = props.app;
    Column::new((
        Text::new(app.read_only().map(|app| app.title)),
        Button::new(Text::new("+"), call("addTodo")),
    ))
}
```

- Generated catalog builders (`Column`, `Button`, `Text`, ...) keep their
  names and setters. Property values become `impl Into<DynamicString>` and
  accept strings, numbers, `DataBinding`, function builders, and `Signal`s.
- `#[component]` replaces `#[derive(A2uiData)]`-driven views and `Element`
  construction. There is no `Template` or `Element` construction by hand.
- `renderer.rs` in `reactive-ui-a2ui` translates the component tree to
  standard A2UI `createSurface`, `updateComponents`, and `updateDataModel`.

## State and paths

`Signal` holds the application state; `Derived` and `ReadSignal::map` project
it. State types derive `Paths`, so every data-model path comes from a state
field and no path string is written by hand:

```rust
use reactive_ui::Paths;

#[derive(Clone, Debug, Default, Serialize, Deserialize, Paths)]
#[serde(rename_all = "camelCase")]
pub struct TodoApp {
    draft: String,
    todos: Vec<Todo>,
    summary: Summary,
}

Signal::new(TodoApp::default())                        // one app signal
app.read_only().map(|app| app.title)                   // a derived value
draft.bind(TodoApp::paths().draft())                   // a typed path
title.bind(TodoApp::paths().todos(3).title())          // a keyed row path
caption.bind(TodoApp::paths().summary().remaining_text()) // a nested path
```

- The derive reads the serde rename rules, so the path segments match the
  serialized data-model keys.
- A `Vec` field gives a keyed accessor that takes the runtime key.
- `#[paths(skip)]` keeps a state field out of the data model.
- `#[paths(leaf)]` marks a field whose value is a scalar, such as an enum.

`DataPath` no longer takes a named string segment: only generated builder code
appends one, and a runtime collection key still uses `index`. Keep one
data-model projection (`TodoApp::data_model()`) for function-argument
resolution, and write it with `reactive_ui::write_path` at typed paths.

## Conditional rendering

CSS `@accessibility.hidden` branches become control-flow components. Both are
ordinary `#[component]` functions:

```rust
Show::new(has_todos).then(For::new(items, |todo| todo.id(), card))  // swap branches
For::new(items, key, render)                                        // keyed rows
```

`Show` swaps its branch through `UpdateComponents`; the hidden branch is not
in the mounted tree. A `Show` without `else_` mounts an empty container.
`For` reconciles rows by key and emits minimal add, move, and remove updates.

## Functions

`Command` derives become `#[function]` handlers collected per mount:

```rust
#[function(catalog = "todo:commands")]
async fn add_todo(ctx: TodoContext, title: String) -> Result<(), String> { ... }
```

- The macro generates the typed input, the context injection, and the handler.
- Mount collects handlers into a `FunctionRegistry`; there is no global
  inventory.
- Catalog documents come from `FunctionRegistry::catalog_documents()`.

## A2A sessions

`Application`/`MountedApplication` are replaced by a `SessionFactory` that
returns a `ReactiveApplication` (usually `InstanceApplication` wrapping a
`ReactiveInstance`) plus a fresh `RendererMessageProcessor`. Stores persist
the state value and restore it into the instance's state signal. See
`crates/a2ui-a2a/README.md`.

## Hosts and workers

The application-worker contract moved to per-app wasm exports
(`initial_messages`, `catalog_documents`, `snapshot_messages`,
`handle_message`). `apps/todo/src/wasm.rs` is the reference.

## Sequencing

`reactive-ui` builds on wasm32; runtime bounds are `MaybeSend`/`MaybeSync`
(`Arc`/`Mutex` native, `Rc`/`RefCell` wasm). Update and snapshot messages are
synchronous; component setup is an async future run once at mount.
