# 16: Seed data before a component list mounts new nodes

**What to build:** A `For` row, a `Show` branch, or any subtree that mounts now emits its `@path` values as `updateDataModel` before the `updateComponents` that mounts it. The renderer data model must hold the value when the new component reads it.

**Blocked by:** 07-show-conditional-component, 08-for-keyed-list-component

**Status:** done

- [x] `ComponentNode::binding_updates()` collects one `UpdateData` per reactive binding in a subtree
- [x] `For` emits the mounted rows' data before its add, move, and remove messages
- [x] `Show` emits the swapped-in branch's data before its `ReplaceSubtree`
- [x] `ComponentState::update` orders data updates before control-flow messages and never sends one value twice in a pass
- [x] Test: `crates/reactive-ui-a2ui/tests/for_list.rs` pins data-before-components for an added row

Notes:

- The symptom was a production page crash (`value.slice` of `undefined` in
  `ChoicePickerView`) when "Add instance" mounted a new row: the row's
  `@path` props resolved against a data model that did not yet hold the new
  instance's fields.
- The message form carries props only, so the renderer cannot seed an added
  subtree itself; the data must arrive as data updates before the component
  list. `ComponentMessage::AddChild` describes the tree, and the values follow
  the `UpdateData` contract the mount already documents.
- Validation: `cargo test --workspace --all-features` (38 test binaries pass),
  `cargo clippy --workspace --all-targets --all-features` clean, the browser
  example worker tests pass, and the production preview adds a third instance
  card and an inline task with no page errors.
