# 05: Embed remote applications through generic adapters

**What to build:** Rust can declare a remotely executed application with typed backend, session, and connectivity configuration. The generic host renders it through the same composition model while independent processors and transports preserve existing remote behavior.

**Blocked by:** 03 — Embed isolated applications through ApplicationHost

**Status:** ready-for-agent

- [ ] A remote application declaration supports `embed` without pretending to own local Rust state or handlers.
- [ ] Application, backend, session, desired connectivity, and host configuration come from Rust declarations and typed paths.
- [ ] The host resolves registered generic transport factories without application-specific TypeScript views, catalogs, or command adapters.
- [ ] Each remote host owns an independent processor and connection and does not share mutable surface state with the parent processor.
- [ ] Backend, session, and connectivity changes dispose old resources before applying a fresh snapshot; duplicate-surface recovery is never used.
- [ ] SharedWorker names and WebSocket URLs retain session routing and worker imports remain statically analyzable.
- [ ] Observed status reaches Rust through declared standard function-call actions, with desired connectivity kept separate from observed status.
- [ ] Remote catalogs arrive before surfaces, executable implementations remain on the backend, and standard outbound envelopes are unchanged.
- [ ] Worker and WebSocket tests cover synchronization, isolation, status, backend changes, offline/online behavior, and reconnection, and the required validation passes.
