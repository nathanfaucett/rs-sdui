# 06: First vertical slice — Counter component (Signal + Button click → UpdateDataModel)

**What to build:** End-to-end working `#[component] async fn Counter()` with local `Signal`, `Text` bound to derived string, `Button` with `on_click` closure updating signal. Mount produces `createSurface` with deterministic IDs. Click emits `UpdateDataModel` for the text path only. Test harness verifies: mount IDs, initial data model, click message shape, updated data model, snapshot preserves components with new data.

**Blocked by:** 05-a2ui-renderer

**Status:** done

- [x] `#[component] async fn Counter(props) -> Template` compiles and runs
- [x] `Column::new((Text::new(count.map(...).bind("/count")), Button::new(Text::new("+"), Event::new("increment"))))`
- [x] Mount: `createSurface` has `root` (Column), `root_i0` (Text with `@path`), `root_i1` (Button with action), `root_i1_i0` (Button label)
- [x] Click: `UpdateData { path: "/count", value: 1 }` → `UpdateDataModel` on wire
- [x] Data model updates, Text re-renders via reactive binding, no `UpdateComponents` for static tree
- [x] Snapshot: same component IDs, `dataModel: {"count": ...}`
- [x] Test: `ReactiveInstance` harness asserts all above (`crates/reactive-ui-a2ui/tests/counter.rs`)

Notes:

- The A2UI catalog places a Button label in its own component, so the mounted tree
  has four components: `root`, `root_i0`, `root_i1`, `root_i1_i0`.
- `ReactiveInstance::on_action` wires a component action event name to a handler.
  `handle_message` runs the handler, flushes microtasks, and renders the diff.
- Nested async children use `ChildTemplate`; catalog builders accept them through
  `IntoChildren`.
