# Todo application

A reusable, server-free Todo A2UI Rust crate for native and browser WASM hosts.

- `src/view.rs`: Todo views, Rust command definitions, and view-owned handlers.
- `catalog.json`: generated A2UI v1.0 interoperability output for `addTodo`, `renameTodo`, `toggleTodo`, `deleteTodo`, `setFilter`, and `clearCompleted`. Do not edit it directly.
- `src/bin/catalog.rs`: deterministic Rust catalog generation and staleness checks.
- `build.rs`: official Basic Catalog Rust code generation.
- `BASIC-NOTICE`: Basic Catalog attribution.

The crate has no application server, transport, renderer, JavaScript runtime, or mount-owned surface identity. Its only native binary generates the catalog. Hosts mount `sdui_todo::application()` with their own surface ID and own any WASM build output.

Run its tests from the repository root:

```sh
cargo test -p sdui-todo
```

Cargo reads `packages/a2ui-svelte-basic/catalog.json` directly. It does not invoke pnpm or require a JavaScript build. `apps/browser-example` consumes this crate for its WebSocket and browser WASM runtimes.

## Commands and generation

Every Todo operation is defined in Rust beside its view. `application()` only selects initial state and the view; mount collects all six handlers and their schemas. Add binds `/draft`; rename, toggle, and delete bind the relative row `id` and `title` inside the standard Todo child template. Filter controls reuse one `setFilter` handler with the Rust `all`, `active`, or `completed` enum. Clear completed has no arguments. Unsigned Rust IDs need no floating-point conversion helper.

Strict argument schemas reject missing, unknown, and wrongly typed fields before Rust executes a transition. Rust also trims titles, rejects blank titles and invalid unsigned integer IDs, and checks for stale items. A direct component-free `callAgentFunction` and its fallback control execute the same collected handler. Successful commands emit path-scoped data updates before an empty correlated `agentFunctionResponse`; failed commands emit only a correlated error and preserve state.

Regenerate and check the application catalog from the repository root:

```sh
pnpm --filter @sdui/todo run generate:catalog
pnpm --filter @sdui/todo run check:catalog
```

Both scripts run the Rust catalog binary. Generation needs no browser, WASM runtime, network access, or TypeScript command definitions. The browser consumes the checked-in JSON through its existing standard catalog loader.
