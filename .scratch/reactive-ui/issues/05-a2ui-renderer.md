# 05: A2UI renderer implementation

**What to build:** `A2uiRenderer` implementing `Renderer` trait. Pure `render(input) -> output` translating `ComponentMessage` ↔ standard A2UI messages. Mount builds deterministic A2UI component tree from `IdAssignment`, converts reactive bindings to `@path`, subscribes signals → `UpdateDataModel`. Update translates messages: `UpdateProps`→`UpdateComponents`, `AddChild`→new component + parent children update, `ReplaceChild`→children swap (orphans allowed via `allowOrphanComponents: true`), `CallFunction`→`CallAgentFunction` via `FunctionRegistry`, `FunctionResponse` correlated. Snapshots rebuild `CreateSurface` from current assignment + signal values.

**Blocked by:** 02-component-builder-trait-and-virtual-tree, 03-component-and-function-macros, 04-in-memory-transport-and-test-harness

**Status:** done

- [x] `build_tree(root, assignment) -> (Vec<Component>, IdAssignment, DataModel)` — deterministic IDs from static path + slot keys
- [x] Reactive bindings → `@path` in props; changed bindings emit `UpdateDataModel`
- [x] `UpdateProps` → `UpdateComponents` with new props
- [x] `AddChild` → create component, insert into parent `children` list, update assignment
- [x] `ReplaceChild` → swap parent `children` entry, orphan old component (renderer option `allow_orphan_components`)
- [x] `CallFunction` → `CallAgentFunction`; `FunctionResponse` → correlated `AgentFunctionResponse`
- [x] `snapshot()` rebuilds `CreateSurface` from current assignment + live signal values
- [x] Integration with test harness (04) passes all spec assertions

## Comments

- `ComponentState` tracks signal changes and emits data updates, preserving the renderer as a pure function. Async `FunctionRegistry` execution and client correlation complete in ticket 09; this renderer translates their standard wire messages.
