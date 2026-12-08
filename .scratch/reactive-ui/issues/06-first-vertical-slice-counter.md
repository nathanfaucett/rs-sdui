# 06: First vertical slice — Counter component (Signal + Button click → UpdateDataModel)

**What to build:** End-to-end working `#[component] async fn Counter()` with local `Signal`, `Text` bound to derived string, `Button` with `on_click` closure updating signal. Mount produces `createSurface` with deterministic IDs. Click emits `UpdateDataModel` for the text path only. Test harness verifies: mount IDs, initial data model, click message shape, updated data model, snapshot preserves components with new data.

**Blocked by:** 05-a2ui-renderer

**Status:** ready-for-agent

- [ ] `#[component] async fn Counter() -> Template` compiles and runs
- [ ] `Column::new((Text::new(count.map(...)), Button::new("+").on_click(...)))`
- [ ] Mount: `createSurface` has `root` (Column), `root_i0` (Text with `@path`), `root_i1` (Button with action)
- [ ] Click: `ComponentMessage::UpdateData { path: "/count", value: 1 }` → `UpdateDataModel` on wire
- [ ] Data model updates, Text re-renders via reactive binding, no `UpdateComponents` for static tree
- [ ] Snapshot: same component IDs, `dataModel: {"count": 1}`
- [ ] Test: `ReactiveInstance` harness asserts all above
