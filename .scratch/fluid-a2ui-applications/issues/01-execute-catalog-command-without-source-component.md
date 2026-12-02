# 01: Execute a catalog command without a source component

**What to build:** An application author declares one counter command in an A2UI catalog and registers its Rust transition independently of the fallback view. A fallback button and a component-free native caller can both execute the command and observe the same state transition and standard function response.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] One application-owned A2UI v1.0 catalog function supplies the command name, argument schema, generated view function builder, generated Rust argument type, and typed command registration without a duplicate handwritten argument struct.
- [ ] The high-level native application stores command behavior independently of component IDs and executes a standard `callAgentFunction` containing no source component ID.
- [ ] The tracer command works both from its fallback function-call action and from a direct native call; a second declared command that no component references is also callable directly.
- [ ] Command arguments are deserialized and validated against the catalog before the transition runs, with missing, unknown, and wrongly typed fields rejected.
- [ ] A successful command commits the next state, emits the correct standard data-model update before its correlated empty success response, and preserves current state in later snapshots.
- [ ] Validation, transition, effect, and state-serialization failures leave the previous state unchanged and produce the appropriate correlated standard error response.
- [ ] Session-serialized execution and external-effect rollback limits remain explicit; no command retry or custom error envelope is introduced.
- [ ] Existing element-scoped event behavior remains temporarily operational so current applications and tests stay green during the expand phase; no compatibility behavior is promised after the contract ticket.
- [ ] Every application, worker, and transport payload remains standard A2UI with no SDUI fields, state manifest, parallel action message, or renderer requirement.
- [ ] Tests exercise the public mount, standard message-handling, state, and snapshot behavior rather than private registries, and the relevant Rust checks pass without new warnings.
