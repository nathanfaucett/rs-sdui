# 02: ComponentBuilder trait, ComponentNode, ComponentMessage, IdAssignment, Renderer trait

**What to build:** The core type contracts that everything else implements. Pure virtual tree with no `id` field; renderer assigns deterministic `RenderId`s via `IdAssignment`. `ComponentBuilder` trait for all components (catalog + user). `ComponentMessage` enum for all renderer instructions. `Renderer` pure function trait. No transport here.

**Blocked by:** 01-core-reactive-primitives

**Status:** ready-for-agent

- [ ] `ComponentNode<R: Reactive>` generic virtual node: `component_type`, `props: Value`, `children: Vec<ComponentNode<R>>`, `reactive_bindings: Vec<ReactiveBinding<R>>` — no `id` field
- [ ] `ReactiveBinding<R>` carries `path: String` + `source: R` for `@path` translation
- [ ] `IdAssignment` tree mirroring `ComponentNode` with `RenderId` assigned from static path + slot keys
- [ ] `ComponentMessage` variants: `UpdateProps`, `AddChild`/`RemoveChild`/`ReplaceChild`/`MoveChild`, `UpdateData`, `CallFunction`, `FunctionResponse`
- [ ] `RenderInput { messages, assignment }` → `RenderOutput { messages, assignment }`
- [ ] `Renderer` trait with pure `render(input) -> Result<output, Error>`
- [ ] `ComponentBuilder` trait: `create_state`, `build`, `update` with `IdAssignment`
- [ ] Unit tests: `IdAssignment` determinism, message round-trip, builder contract compliance
