# 02: Inline applications into typed parent slots

**What to build:** An application can be inlined through a typed field in another application's state. Its native components, bindings, and commands work at that prefix while the parent owns the complete state and atomic transition.

**Blocked by:** 01 — Typed view scopes and template item paths

**Status:** ready-for-agent

- [x] The state derive produces a typed slot combining serialized path and typed read/replace access, with incompatible root or child types rejected during compilation.
- [x] `inline` renders child components directly in the parent surface without creating a child surface or requiring `ApplicationHost`.
- [x] Two inline instances of one application type have distinct deterministic component IDs, data prefixes, and scoped command catalogs.
- [x] The selected parent slot owns initial child state and no second child initial state is mounted or merged.
- [x] Child pure transitions and effects read and replace only the selected field for rendered actions and direct component-free calls.
- [x] Inline catalog export, mount registration, and dispatch share deterministic scoped definitions while official renderer functions remain unscoped.
- [x] Child, effect, and parent serialization failures preserve the complete previous parent state and emit no partial updates.
- [x] Public application tests cover nested composition, scoped formatting and arguments, rollback, snapshots, and duplicate-definition failures.
- [x] Documentation describes inline ownership and static-field limits, and the required validation passes.

## Comments

Implemented derived typed slots, native inline composition, deterministic component and command scopes, recursive handler adaptation, and atomic parent rollback. Added public runtime and compile-fail coverage for duplicate definitions, incompatible slots, dynamic collection rejection, nested composition, renderer-function boundaries, snapshots, and failure recovery. Updated the SDUI guides.

Validation: `cargo test --workspace --all-features`; `cargo clippy --workspace --all-targets --all-features`; `cargo check -p sdui --no-default-features`; `cargo check -p sdui --target wasm32-unknown-unknown --all-features`. The no-default-feature check retains the existing dead-code warnings; required all-feature validation has no warnings.
