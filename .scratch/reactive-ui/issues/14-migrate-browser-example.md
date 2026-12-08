# 14: Migrate browser-example app to reactive-ui

**What to build:** Rewrite `apps/browser-example` using `reactive-ui` crates. Replace `sdui` `Application`, `ViewScope`, `Element` with `#[component]` functions, `Signal`, `Show`, `For`, `#[function]`. Handle `RemoteApplication` embedding, `ApplicationHost` target surface swapping, multiple instances with shared session/backends, inline Todo composition. Mount via A2UI renderer over WebSocket transport.

**Blocked by:** 13-migrate-todo-app

**Status:** ready-for-agent

- [ ] `#[component] async fn BrowserApp() -> Template` with `Signal<Vec<Instance>>`, inline Todo via `Show`/`For`
- [ ] `RemoteApplication` embedding: `Show`/`For` over instance list, each instance embeds remote surface via `ApplicationHost` target swap
- [ ] Instance add/remove: `For` keyed diff on instance list with `instance.id()` key
- [ ] Backend/session selection: `Signal` for each instance, `effect` persists to localStorage
- [ ] Connection status: `#[function]` handlers for backend/session/online changes
- [ ] Theme: `#[function(catalog="application")] async fn set_theme(mode: ThemeMode)`
- [ ] Tests: `ReactiveInstance` harness covers instance lifecycle, remote sync, inline composition
- [ ] Remove `sdui` dependency from `apps/browser-example`
