# Todo application

A reusable, server-free Todo A2UI Rust crate for native and browser WASM hosts.

- `src/view.rs`: Todo views, Rust command definitions, and view-owned handlers.
- `build.rs`: official Basic Catalog Rust code generation.
- `BASIC-NOTICE`: Basic Catalog attribution.

The crate has no application server, transport, renderer, JavaScript runtime, native binary, or mount-owned surface identity. Hosts mount `sdui_todo::application()` with their own surface ID and own any WASM build output.

Run its tests from the repository root:

```sh
cargo test -p sdui-todo
```

Cargo reads `packages/a2ui-svelte-basic/catalog.json` directly. It does not invoke pnpm or require a JavaScript build. `apps/browser-example` consumes this crate for its WebSocket and browser WASM runtimes.

## Commands and runtime catalogs

Every Todo operation is defined in Rust beside its view. `application()` only selects initial state and the view; mount collects all six handlers and their schemas. Add binds the derived `/draft` path; rename, toggle, and delete use derived relative item paths inside the standard Todo child template. Filter controls reuse one `setFilter` handler with the Rust `all`, `active`, or `completed` enum. Clear completed has no arguments. Unsigned Rust IDs need no floating-point conversion helper.

Strict argument schemas reject missing, unknown, and wrongly typed fields before Rust executes a transition. Rust also trims titles, rejects blank titles and invalid unsigned integer IDs, and checks for stale items. A direct component-free `callAgentFunction` and its fallback control execute the same collected handler. Successful commands emit path-scoped data updates before an empty correlated `agentFunctionResponse`; failed commands emit only a correlated error and preserve state.

There is no Todo command JSON file in the repository. `MountedApplication::catalog_documents()` returns the standard schema-only A2UI catalog collected from the mounted view. The worker and native server send those documents during connection bootstrap, and the generic browser connector registers them before processing the first surface. Server functions remain on their Rust backend; clients receive declarations only, never Rust implementations.
