# 07: Show conditional component (ReplaceChild branch swap)

**What to build:** `#[component] async fn Show(props: ShowProps) -> Template` where `ShowProps { when: ReadSignal<bool>, then: Template, else_: Option<Template> }`. Tracks `when` signal; on change emits `ReplaceChild` swapping `thenTemplate`/`else_` (each a `ChildTemplate` with distinct component ID). Inactive branch truly absent from A2UI tree (not CSS-hidden). Test harness verifies: initial branch mounted, toggle emits `UpdateComponents` with `ReplaceChild`, new branch mounted, old branch orphaned, signal bindings on new branch active.

**Blocked by:** 05-a2ui-renderer, 06-first-vertical-slice-counter

**Status:** ready-for-agent

- [ ] `ShowBuilder` implements `ComponentBuilder` with `State { when_binding, then_tmpl, else_tmpl, current_branch }`
- [ ] `build` mounts initial branch via `ChildTemplate`
- [ ] `update` detects `when` change, emits `ReplaceChild { parent_id, old_id, new_child }`
- [ ] A2UI renderer: `ReplaceChild` → `UpdateComponents` with parent `children` swap + `allow_orphan_components: true`
- [ ] Old branch component becomes orphan (not in tree), new branch mounts with fresh IDs
- [ ] Reactive bindings on new branch subscribe and emit `UpdateDataModel`
- [ ] Test: `Show::new(flag).then(|| PanelA()).else_(|| PanelB())` toggles via flag signal
