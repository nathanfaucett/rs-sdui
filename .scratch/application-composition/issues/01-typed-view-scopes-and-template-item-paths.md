# 01: Typed view scopes and template item paths

**What to build:** Existing applications use strict derived paths throughout their views. Root and nested fields, collection items, dynamic arguments, validation, and formatting expressions all use one scoped path model without changing current A2UI behavior.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Application views receive a view scope that supplies typed paths without exposing current state, component IDs, or surface IDs.
- [ ] Standalone root views retain their existing component JSON, catalog JSON, state transitions, and snapshots.
- [ ] Derived paths continue to respect Serde names, renaming, flattening, skipping, nested structs, and collection fields.
- [ ] Collection templates provide a typed item-view callback and correct relative item paths without high-level raw `DataBinding` construction.
- [ ] Scoped absolute paths work in dynamic function arguments, checks, action context, and formatting-template syntax without post-serialization JSON rewriting.
- [ ] Existing high-level examples, tests, and Todo views use derived paths instead of manually constructed data paths.
- [ ] Compile-time tests cover invalid path usage and runtime tests cover root and collection-scope behavior.
- [ ] Relevant guides distinguish high-level typed paths from the low-level binding escape hatch, and the required Rust and TypeScript validation passes.
