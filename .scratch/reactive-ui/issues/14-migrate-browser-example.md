# 14: Migrate browser-example app to reactive-ui

**What to build:** Rewrite `apps/browser-example` using `reactive-ui` crates. Replace `sdui` `Application`, `ViewScope`, `Element` with `#[component]` functions, `Signal`, `Show`, `For`, `#[function]`. Handle `RemoteApplication` embedding, `ApplicationHost` target surface swapping, multiple instances with shared session/backends, inline Todo composition. Mount via A2UI renderer over WebSocket transport.

**Blocked by:** 13-migrate-todo-app

**Status:** done

- [x] `#[component] async fn BrowserShell(props) -> Template` with `Signal<BrowserApp>`, inline Todo as a nested child component (`child_template`)
- [x] `RemoteApplication` embedding: `For` over the instance list, each instance embeds one remote surface through `ApplicationHost` (`targetSurfaceId: main`)
- [x] Instance add/remove: `For` keyed diff on `instance.id()`
- [ ] Backend/session selection: `Signal` for each instance, `effect` persists to localStorage — the shell state lives in the WASM worker; browser-side persistence stays in the worker session. No local storage driver exists in Rust.
- [x] Connection status: `#[function]` handlers for `setBackend`, `setOnline`, and `setConnectionStatus`
- [x] Theme: the catalog function `setTheme` is a renderer-side call from the generated `application` functions module (the renderer executes it; the agent never runs it)
- [x] Tests: `ReactiveInstance` harness covers mount, both catalogs on one surface, instance lifecycle, inline composition, and the snapshot
- [x] Remove `sdui` dependency from `apps/browser-example`
