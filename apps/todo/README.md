# Todo application

A reusable, server-free Todo SDUI Rust crate for native and browser WASM hosts.

- `src/`: Todo state, actions, views, generated Basic Catalog helpers, and WASM adaptation.
- `build.rs`: Basic Catalog Rust code generation.
- `BASIC-NOTICE`: Basic Catalog attribution.

The crate has no native binaries, application server, transport, renderer, JavaScript package, or mount-owned surface identity. Hosts mount `sdui_todo::application()` with their own surface ID and own any WASM build output.

Run its tests from the repository root:

```sh
cargo test -p sdui-todo
```

Cargo reads `packages/a2ui-svelte-basic/catalog.json` directly. It does not invoke pnpm or require a JavaScript build. `apps/browser-example` consumes this crate for its native JSON, WebSocket, and browser WASM demonstrations.
