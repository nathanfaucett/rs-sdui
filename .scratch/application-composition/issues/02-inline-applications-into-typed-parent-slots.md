# 02: Inline applications into typed parent slots

**What to build:** An application can be inlined through a typed field in another application's state. Its native components, bindings, and commands work at that prefix while the parent owns the complete state and atomic transition.

**Blocked by:** 01 — Typed view scopes and template item paths

**Status:** ready-for-agent

- [ ] The state derive produces a typed slot combining serialized path and typed read/replace access, with incompatible root or child types rejected during compilation.
- [ ] `inline` renders child components directly in the parent surface without creating a child surface or requiring `ApplicationHost`.
- [ ] Two inline instances of one application type have distinct deterministic component IDs, data prefixes, and scoped command catalogs.
- [ ] The selected parent slot owns initial child state and no second child initial state is mounted or merged.
- [ ] Child pure transitions and effects read and replace only the selected field for rendered actions and direct component-free calls.
- [ ] Inline catalog export, mount registration, and dispatch share deterministic scoped definitions while official renderer functions remain unscoped.
- [ ] Child, effect, and parent serialization failures preserve the complete previous parent state and emit no partial updates.
- [ ] Public application tests cover nested composition, scoped formatting and arguments, rollback, snapshots, and duplicate-definition failures.
- [ ] Documentation describes inline ownership and static-field limits, and the required validation passes.
