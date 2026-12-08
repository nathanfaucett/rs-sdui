# 13: Migrate todo app to reactive-ui

**What to build:** Rewrite `apps/todo` using `reactive-ui` crates. Replace `sdui` `Application`, `ViewScope`, `Element`, `Template` with `#[component]` functions, `Signal`, `Show`, `For`, `#[function]`. Mount via `ReactiveInstance` with A2UI renderer + in-memory transport (tests) or WebSocket (prod). All existing behavior preserved: add, toggle, rename, delete, filter, clear completed, persistence.

**Blocked by:** 05-a2ui-renderer, 07-show-conditional-component, 08-for-keyed-list-component, 09-function-macro-and-registry, 11-sdui-codegen-componentbuilder-impls

**Status:** ready-for-agent

- [ ] `#[component] async fn TodoApp() -> Template` with `Signal<Vec<Todo>>`, `Signal<Filter>`, `Signal<String>` (draft)
- [ ] `For::new(todos, |t| t.id(), |t| TodoItem::new(t))` — keyed diff on toggle/delete
- [ ] `Show::new(filter.map(...)).then(|| ...).else_(|| ...)` for filter branches
- [ ] `#[function]` handlers for add/rename/toggle/delete/clear (replace `Command` derive)
- [ ] `effect` persists todos to local storage / server
- [ ] WASM build works via `wasm-pack` + A2UI renderer over WebSocket transport for browser demo
- [ ] Tests: `ReactiveInstance` harness covers all CRUD + filter + persistence
- [ ] Remove `sdui` dependency from `apps/todo`
