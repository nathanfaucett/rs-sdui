# 05: Embed remote applications through generic adapters

**What to build:** Rust can declare a remotely executed application with typed backend, session, and connectivity configuration. The generic host renders it through the same composition model while independent processors and transports preserve existing remote behavior.

**Blocked by:** 03 — Embed isolated applications through ApplicationHost

**Status:** ready-for-agent

- [x] A remote application declaration supports `embed` without pretending to own local Rust state or handlers.
- [x] Application, backend, session, desired connectivity, and host configuration come from Rust declarations and typed paths.
- [x] The host resolves registered generic transport factories without application-specific TypeScript views, catalogs, or command adapters.
- [x] Each remote host owns an independent processor and connection and does not share mutable surface state with the parent processor.
- [x] Backend, session, and connectivity changes dispose old resources before applying a fresh snapshot; duplicate-surface recovery is never used.
- [x] SharedWorker names and WebSocket URLs retain session routing and worker imports remain statically analyzable.
- [x] Observed status reaches Rust through declared standard function-call actions, with desired connectivity kept separate from observed status.
- [x] Remote catalogs arrive before surfaces, executable implementations remain on the backend, and standard outbound envelopes are unchanged.
- [x] Worker and WebSocket tests cover synchronization, isolation, status, backend changes, offline/online behavior, and reconnection, and the required validation passes.

## Comments

Implemented typed Rust remote declarations and a processor-scoped `RemoteApplicationRegistry`. The generic Svelte host owns independent remote processors and connections, recreates them on configuration changes, handles desired offline/online state, and emits observed status through standard parent-surface agent calls. Plain function-call properties avoid the official resolver's executable-action conversion while retaining Rust registration and inline command scoping.

Validation: `cargo test --workspace --all-features`; `cargo clippy --workspace --all-targets --all-features`; `pnpm --filter @sdui/a2ui-svelte check`; `pnpm --filter @sdui/a2ui-svelte test`; `pnpm --filter @sdui/web test`; all recursive package checks and `pnpm run lint`. Svelte autofixer reports no errors; its remaining suggestions concern intentional external-connection state synchronized in `$effect`.
