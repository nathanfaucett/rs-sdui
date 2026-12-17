# 07: Show conditional component (ReplaceChild branch swap)

**What to build:** `#[component] async fn Show(props: ShowProps) -> Template` where `ShowProps { when: ReadSignal<bool>, then: Template, else_: Option<Template> }`. Tracks `when` signal; on change emits `ReplaceChild` swapping `thenTemplate`/`else_` (each a `ChildTemplate` with distinct component ID). Inactive branch truly absent from A2UI tree (not CSS-hidden). Test harness verifies: initial branch mounted, toggle emits `UpdateComponents` with `ReplaceChild`, new branch mounted, old branch orphaned, signal bindings on new branch active.

**Blocked by:** 05-a2ui-renderer, 06-first-vertical-slice-counter

**Status:** done

- [x] `ShowBuilder` implements `ComponentBuilder` with `State { when_binding, then_tmpl, else_tmpl, current_branch }`
- [x] `build`/`mount` mounts the initial branch through `ChildTemplate`
- [x] `update` detects the `when` change and emits `ComponentMessage::ReplaceSubtree`
- [x] A2UI renderer: `ReplaceSubtree` → one `UpdateComponents` with the new subtree, `allow_orphan_components: true`
- [x] Old branch component leaves the tree; the new branch mounts with fresh keyed IDs
- [x] Node updaters run before binding diffing, so a nested `Show` swaps only its own slot
- [x] Test: `crates/reactive-ui-a2ui/tests/show.rs` covers a root `Show` and a nested `Show`

Notes:

- The branch is transparent: the `Show` node _is_ the active branch node, so no
  extra container component enters the A2UI tree.
- `ReplaceSubtree` keeps the node's own render ID and re-assigns IDs to the new
  subtree. The message is internal; the wire message stays `updateComponents`.
- A `Show` with no `else_` branch keeps the `then` branch mounted when the signal
  is false. Use an empty `Column::new(())` when nothing must show.
