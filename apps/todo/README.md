# Todo application

A reusable, server-free Todo A2UI Rust crate for native and browser WASM hosts.

- `src/`: Todo state, actions, views, generated Basic and application Catalog helpers, and WASM adaptation.
- `catalog.ts`: the application-owned command declaration used to generate `catalog.json`.
- `catalog.json`: the generated A2UI v1.0 catalog for `addTodo`, `renameTodo`, `toggleTodo`, `deleteTodo`, `setFilter`, and `clearCompleted`.
- `scripts/generate-catalog.ts`: deterministic catalog generation and staleness checks.
- `build.rs`: Basic and application Catalog Rust code generation, including generated argument types, filter enum, view calls, and typed registration.
- `BASIC-NOTICE`: Basic Catalog attribution.

The crate has no native binaries, application server, transport, renderer, JavaScript package, or mount-owned surface identity. Hosts mount `sdui_todo::application()` with their own surface ID and own any WASM build output.

Run its tests from the repository root:

```sh
cargo test -p sdui-todo
```

Cargo reads `packages/a2ui-svelte-basic/catalog.json` directly. It does not invoke pnpm or require a JavaScript build. `apps/browser-example` consumes this crate for its WebSocket and browser WASM runtimes.

## Commands and generation

Every Todo operation is a catalog command registered independently of the fallback component tree. `application()` registers all six commands; hosts constructing an application with restored state or an instrumented view can reuse `register_commands()`.

The fallback uses generated function-call builders. Add binds `/draft`; rename, toggle, and delete bind the relative row `id` and `title` inside the standard Todo child template. Filter controls call `setFilter` with the generated `all`, `active`, or `completed` enum. Clear completed has no arguments. Strict argument schemas reject missing, unknown, and wrongly typed fields before Rust executes a transition. Rust also trims titles, rejects blank titles and invalid unsigned integer IDs, and checks for stale items.

A direct component-free `callAgentFunction` and its fallback control execute the same transition. Successful commands emit path-scoped data updates before an empty correlated `agentFunctionResponse`; failed commands emit only a correlated error and preserve state. Standard low-level `Event` authoring remains available elsewhere, but Todo uses no element-scoped Rust event handlers.

Regenerate and check the application catalog from the repository root:

```sh
pnpm --filter @sdui/todo run generate:catalog
pnpm --filter @sdui/todo run check:catalog
```
