# Todo application

A reusable, server-free Todo A2UI Rust crate for native and browser WASM hosts.

- `src/view.rs`: Todo views, Rust command definitions, and view-owned handlers.
- `build.rs`: official Basic Catalog Rust code generation.
- `BASIC-NOTICE`: Basic Catalog attribution.

The crate has no application server, transport, renderer, JavaScript runtime, native binary, or mount-owned surface identity. Hosts call `sdui_todo::mount(surface_id)`, which returns a `ReactiveInstance` and the shared `Signal<TodoApp>`. Hosts own any WASM build output. `src/wasm.rs` exports the application-worker contract (`initial_messages`, `catalog_documents`, `snapshot_messages`, `handle_message`) for browser workers.

Run its tests from the repository root:

```sh
cargo test -p sdui-todo
```

Cargo reads `packages/a2ui-svelte-basic/catalog.json` directly. It does not invoke pnpm or require a JavaScript build. `apps/browser-example` consumes this crate for its WebSocket and browser WASM runtimes.

## Commands and runtime catalogs

Every Todo operation is defined in Rust beside its view as a `#[function]` handler. Mount collects all six handlers into a per-mount `FunctionRegistry`. `TodoApp`, `Todo`, and `Summary` derive `Paths`, so every data-model path comes from a state field and no path string is written by hand: add binds `TodoApp::paths().draft()`, the caption binds `TodoApp::paths().summary().remaining_text()`, and rename, toggle, and delete use `TodoApp::paths().todos(id).title()` inside the keyed `For` rows. `TodoApp::data_model()` writes the same paths for function-argument resolution. Filter controls reuse one `setFilter` handler with the Rust `all`, `active`, or `completed` enum. Clear completed has no arguments. Unsigned Rust IDs need no floating-point conversion helper.

Handlers deserialize typed arguments before executing a transition; malformed arguments return a correlated error. Rust also trims titles, rejects blank titles and invalid unsigned integer IDs, and checks for stale items. A direct component-free `callAgentFunction` and its fallback control execute the same collected handler. Successful commands emit path-scoped data updates before an empty correlated `agentFunctionResponse`; failed commands emit only a correlated error and preserve state.

There is no Todo command JSON file in the repository. `sdui_todo::catalog_documents()` returns the packaged basic catalog and schema-only command declarations collected from the mounted function registry. The worker and native server send those documents during connection bootstrap, and the generic browser connector registers them before processing the first surface. Server functions remain on their Rust backend; clients receive declarations only, never Rust implementations.
