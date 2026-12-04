# 01: Typed view scopes and template item paths

**What to build:** Existing applications use strict derived paths throughout their views. Root and nested fields, collection items, dynamic arguments, validation, and formatting expressions all use one scoped path model without changing current A2UI behavior.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [x] Application views receive a view scope that supplies typed paths without exposing current state, component IDs, or surface IDs.
- [x] Standalone root views retain their existing component JSON, catalog JSON, state transitions, and snapshots.
- [x] Derived paths continue to respect Serde names, renaming, flattening, skipping, nested structs, and collection fields.
- [x] Collection templates provide a typed item-view callback and correct relative item paths without high-level raw `DataBinding` construction.
- [x] Scoped absolute paths work in dynamic function arguments, checks, action context, and formatting-template syntax without post-serialization JSON rewriting.
- [x] Existing high-level examples, tests, and Todo views use derived paths instead of manually constructed data paths.
- [x] Compile-time tests cover invalid path usage and runtime tests cover root and collection-scope behavior.
- [x] Relevant guides distinguish high-level typed paths from the low-level binding escape hatch, and the required Rust and TypeScript validation passes.

## Comments

Implemented scoped application views, typed template item callbacks, and typed formatting placeholders. Migrated Todo and high-level tests away from raw item bindings. Added compile-fail coverage for unknown fields and incorrect item types.

Validation: `cargo test --workspace --all-features`; `cargo clippy --workspace --all-targets --all-features`; `pnpm run check`; `pnpm run build`.
