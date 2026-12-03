# 01: Add Rust-defined view commands

**What to build:** An application developer can declare command arguments and behavior in Rust, use typed reusable actions in a view, mount and dispatch those commands, and export their standard catalog JSON. Pure transitions, effects, and headless declarations use the same public authoring model. The superseded registration path remains temporarily so existing applications stay green.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Named Rust command definitions provide typed argument deserialization, schema metadata, and call builders for strings, numbers, booleans, scalar string enums, optional fields, empty arguments, and documented Serde naming rules.
- [ ] View calls accept the appropriate standard dynamic inputs while handlers receive resolved concrete Rust values; unsupported definitions and invalid typed calls fail with focused compile-time diagnostics.
- [ ] A shared Rust catalog definition supplies catalog identity and metadata, and command definitions supply wire names and descriptions without imported application command JSON.
- [ ] Pure and asynchronous effect handlers are owned by views and create reusable typed actions with the correct catalog ID, function name, and arguments.
- [ ] A view can explicitly declare a headless command with no associated button, and direct component-free calls execute it through the same handler.
- [ ] High-level actions retain standard wire actions plus Rust registration data through component construction and view flattening; low-level actions without handlers remain supported.
- [ ] One collection pass discovers commands in nested children, child references, child lists, and list templates without re-evaluating the view or scanning serialized JSON to recover behavior.
- [ ] Handler clones are deduplicated across repeated actions, while different registrations for one catalog function, incompatible metadata, and application state-type mismatches fail mount and export with actionable errors.
- [ ] Mounted execution preserves typed validation, transition and effect behavior, state rollback, data-model updates, correlated responses, fixed components, snapshots, native threading, and WASM-local effects.
- [ ] An unmounted application exports deterministic standard schema-only catalog JSON through the same collector used by mount, including dynamic common-type references and the standard function union.
- [ ] Public application integration tests cover exported JSON, emitted actions, view and direct dispatch, repeated handlers, headless commands, nested templates, effects, collection failures, rollback, and single view evaluation.
- [ ] Existing application tests remain green during this temporary expand stage, and no old API is advertised as the preferred authoring path in new examples.
