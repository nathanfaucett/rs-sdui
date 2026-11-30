# 03: Mount A2A sessions with explicit surface identity

**What to build:** New and restored A2A sessions mount the static application with an explicit surface ID. Initial output, actions, recovery snapshots, function interactions, and close retain standard behavior without application-owned identity or template re-evaluation.

**Blocked by:** 01: Enforce one-shot static application mount

**Status:** ready-for-agent

- [ ] A2A session creation supplies the surface ID to mount rather than recovering it from the unmounted application definition.
- [ ] Restoring durable state mounts a fresh static template once, validates it completely, and emits one authoritative initial surface with current state.
- [ ] New and restored sessions use the mount-selected identity for action validation, snapshots, updates, renderer-function context, and close.
- [ ] Snapshot and task-history recovery reuse fixed component definitions and generated action source IDs without invoking view template functions again.
- [ ] Session isolation by principal, tenant, and context remains intact, and actions for another surface are rejected.
- [ ] Existing action, agent-function, renderer-function, cancellation, failed-save, and recovery behavior continues to work with static mounted applications.
- [ ] Failed restoration produces no partial mounted session or partial authoritative surface.
- [ ] A2A integration tests prove mount identity and one-shot behavior through existing executor, session-store, task-history, and standard-message seams without new test-only runtime internals.
- [ ] A2A tests with all relevant features pass without compatibility constructors, legacy restore paths, protocol changes, or custom message fields.
