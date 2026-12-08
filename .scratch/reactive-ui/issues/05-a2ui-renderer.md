# 05: A2UI renderer implementation

**What to build:** `A2uiRenderer` implementing `Renderer` trait. Pure `render(input) -> output` translating `ComponentMessage` ↔ standard A2UI messages. Mount builds deterministic A2UI component tree from `IdAssignment`, converts reactive bindings to `@path`, subscribes signals → `UpdateDataModel`. Update translates messages: `UpdateProps`→`UpdateComponents`, `AddChild`→new component + parent children update, `ReplaceChild`→children swap (orphans allowed via `allowOrphanComponents: true`), `CallFunction`→`CallAgentFunction` via `FunctionRegistry`, `FunctionResponse` correlated. Snapshots rebuild `CreateSurface` from current assignment + signal values.

**Blocked by:** 02-component-builder-trait-and-virtual-tree, 03-component-and-function-macros, 04-in-memory-transport-and-test-harness

**Status:** ready-for-agent

- [ ] `build_tree(root, id_gen) -> (Vec<Component>, IdAssignment)` — deterministic IDs from static path + slot keys
- [ ] Reactive bindings → `@path` in props; subscription emits `UpdateDataModel` on change
- [ ] `UpdateProps` → `UpdateComponents` with new props
- [ ] `AddChild` → create component, insert into parent `children` list, update assignment
- [ ] `ReplaceChild` → swap parent `children` entry, orphan old component (renderer option `allow_orphan_components`)
- [ ] `CallFunction` → `CallAgentFunction` with correlation ID; `FunctionRegistry` executes handler, returns `FunctionResult`, emit `AgentFunctionResponse`
- [ ] `snapshot()` rebuilds `CreateSurface` from current assignment + live signal values
- [ ] Integration with test harness (04) passes all spec assertions
