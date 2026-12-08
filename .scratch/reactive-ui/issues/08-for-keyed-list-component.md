# 08: For keyed list component (AddChild/RemoveChild/MoveChild)

**What to build:** `#[component] async fn For<Item, Key>(props: ForProps<Item, Key>) -> Template` where `ForProps { items: ReadSignal<Vec<Item>>, key: fn(&Item) -> String, child: fn(&Item) -> Template }`. Keyed diff on `items` via `key` function; emits `AddChild` for new keys, `RemoveChild` for deleted keys, `MoveChild` for reordered keys. Each child is a `Template` with distinct component ID derived from key. Test harness verifies: initial list, append, prepend, remove, reorder produce minimal messages; stable IDs across operations; signal bindings per item update independently.

**Blocked by:** 05-a2ui-renderer, 06-first-vertical-slice-counter

**Status:** ready-for-agent

- [ ] `ForBuilder` state: `HashMap<String, ChildSlot>` tracking key → `{ child_id, index, template }`
- [ ] `update` diffs new keys vs old: added → `AddChild`, removed → `RemoveChild`, moved → `MoveChild`
- [ ] A2UI renderer: `AddChild` inserts component + parent children update, `RemoveChild` orphans, `MoveChild` updates parent children order
- [ ] Child component IDs stable: derived from key (e.g., `item_<key>`)
- [ ] Per-item signal bindings (e.g., `item.title`) subscribe to correct data path
- [ ] Test: list with `id` key, operations assert minimal `UpdateComponents` count and correct final order
