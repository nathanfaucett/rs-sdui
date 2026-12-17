# 08: For keyed list component (add/move/remove diff)

**What to build:** `For::new(items, |item| item.id(), |item| ItemView(item))` performing keyed diff on `item.id()` and emitting minimal `AddChild`/`RemoveChild`/`MoveChild` `UpdateComponents`. Keeps child IDs stable across moves. Test harness verifies: initial list mount, add emits one add, remove emits one remove, move emits one move and no re-mount.

**Blocked by:** 05-a2ui-renderer, 06-first-vertical-slice-counter

**Status:** done

- [x] `ForBuilder` implements `ComponentBuilder` with keyed row state
- [x] `For::new(items, key, render)` takes a list signal, a key function, and a render function
- [x] Keyed diff emits add, move, and remove only
- [x] Moved rows keep their component IDs (no re-mount)
- [x] New rows and their children get fresh keyed render IDs
- [x] Test: `crates/reactive-ui-a2ui/tests/for_list.rs` covers mount, add, remove, and move

Notes:

- The list signal holds the whole list, so `For` reconciles rows by key. Row
  content then updates through the row's own reactive bindings.
- `For` rows are children of the `For` node. `container(...)` sets that component
  type (default `Column`).
- Items must be `Serialize + DeserializeOwned` because the erased signal stores
  them as JSON.
