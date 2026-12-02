# Todo application

A reusable, server-free Todo A2UI Rust crate for native and browser WASM hosts.

- `src/`: Todo state, actions, views, generated Basic and application Catalog helpers, and WASM adaptation.
- `catalog.ts`: the application-owned command declaration used to generate `catalog.json`.
- `catalog.json`: the generated A2UI v1.0 command catalog, including `addTodo` and its argument schema.
- `scripts/generate-catalog.ts`: deterministic catalog generation and staleness checks.
- `build.rs`: Basic and application Catalog Rust code generation, including the generated `AddTodoArgs` type, view call, and typed registration.
- `BASIC-NOTICE`: Basic Catalog attribution.

The crate has no native binaries, application server, transport, renderer, JavaScript package, or mount-owned surface identity. Hosts mount `sdui_todo::application()` with their own surface ID and own any WASM build output.

Run its tests from the repository root:

```sh
cargo test -p sdui-todo
```

Cargo reads `packages/a2ui-svelte-basic/catalog.json` directly. It does not invoke pnpm or require a JavaScript build. `apps/browser-example` consumes this crate for its WebSocket and browser WASM runtimes.

## Commands and generation

`addTodo` is registered independently of the fallback component tree. A direct standard `callAgentFunction` and the ordinary Add button execute the same Rust transition. The fallback uses the generated function-call builder with `/draft` as a standard dynamic argument. Other Todo actions temporarily remain element-scoped during migration. Successful commands emit path-scoped data updates before an empty correlated `agentFunctionResponse`; failed commands emit only a correlated error and preserve state.

Regenerate and check the application catalog from the repository root:

```sh
pnpm --filter @sdui/todo run generate:catalog
pnpm --filter @sdui/todo run check:catalog
```
