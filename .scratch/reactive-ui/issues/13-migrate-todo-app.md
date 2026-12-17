# 13: Migrate todo app to reactive-ui

**What to build:** Rewrite `apps/todo` using `reactive-ui` crates. Replace `sdui` `Application`, `ViewScope`, `Element`, `Template` with `#[component]` functions, `Signal`, `Show`, `For`, `#[function]`. Mount via `ReactiveInstance` with A2UI renderer + in-memory transport (tests) or WebSocket (prod). All existing behavior preserved: add, toggle, rename, delete, filter, clear completed, persistence.

**Blocked by:** 05-a2ui-renderer, 07-show-conditional-component, 08-for-keyed-list-component, 09-function-macro-and-registry, 11-sdui-codegen-componentbuilder-impls

**Status:** done

- [x] `#[component] async fn TodoApp() -> Template` with `Signal<Vec<Todo>>`, `Signal<Filter>`, `Signal<String>` (draft)
- [x] `For::new(todos, |t| t.id(), |t| TodoItem::new(t))` — keyed diff on toggle/delete
- [x] `Show::new(filter.map(...)).then(|| ...).else_(|| ...)` for filter branches
- [x] `#[function]` handlers for add/rename/toggle/delete/clear (replace `Command` derive)
- [x] Persistence reviewed: the old app had none; state stays in memory per worker
- [x] WASM build works via `wasm-pack`; worker exports serve the browser contract (WebSocket transport is ticket 10)
- [x] Tests: `ReactiveInstance` harness covers all CRUD + filter + snapshots + catalogs
- [x] Remove `sdui` dependency from `apps/todo`

Notes:

- One `Signal<TodoApp>` in props; `Derived` values project the draft, visible
  rows, summary caption, and filter flags. `ForBuilder` diffs rows by task ID;
  `ShowBuilder` drives the list, empty state, filter variants, and the
  clear-completed button.
- Paths are typed: `TodoApp::paths()` builds `DataPath`s, and
  `TodoApp::data_model()` resolves function `@path` arguments against the same
  projection. No hand-written path strings remain.
- Multi-pass `ReactiveInstance::refresh` settles nested control flow. `Show`
  delegates to the active branch's own updater between swaps, so a `For`
  inside a `Show` branch keeps diffing. A hidden `Show` without `else_`
  mounts an empty `Column`.
- Successful handlers return `()`, preserving the old empty correlated
  response. `catalog_documents()` serves the packaged basic catalog plus
  schema-only declarations from the mounted registry.
- `src/wasm.rs` exports `initial_messages`, `catalog_documents`,
  `snapshot_messages`, and `handle_message`. Mount uses `block_on` because
  child-template futures never yield.
- Runtime bounds are `MaybeSend`/`MaybeSync`: `Arc`/`Mutex` on native,
  `Rc`/`RefCell` on WASM. Boxed futures and closure aliases are cfg-split.
- Validation: `cargo test -p reactive-ui -p reactive-ui-a2ui -p sdui-codegen
-p sdui-todo --all-features`, clippy clean,
  `cargo check -p sdui-todo --target wasm32-unknown-unknown`, and
  `wasm-pack build apps/todo --dev --target web` (artifact removed after
  validation).
