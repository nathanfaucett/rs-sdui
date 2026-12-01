# 02: Make browser mount identity single-owned

**What to build:** A browser runtime receives its surface ID from one mount owner before the WASM application produces initial messages. Renderer mounts consume the resulting standard surface instead of independently configuring or rewriting application identity.

**Blocked by:** 01: Enforce one-shot static application mount

**Status:** done

- [x] WASM exports and worker startup accept mount identity before initial messages are generated, and application construction alone does not materialize the template.
- [x] Each browser runtime has one surface-ID owner; renderer and transport adapters do not independently invent, namespace, or rewrite that identity.
- [x] The browser renderer adapter mounts the created application surface without requiring duplicate application surface configuration.
- [x] Initial messages, snapshots, outbound action validation, updates, and close consistently use the mount-selected surface ID.
- [x] Todo add, edit, complete, reopen, delete, filter, validation, and clear-completed behavior works through both WASM SharedWorker and native WebSocket connections.
- [x] Two connections with the same runtime session synchronize data while different sessions remain independent.
- [x] Reconnect and late-connection snapshots preserve current data and fixed component definitions without invoking the view template again.
- [x] Generated action source IDs remain stable across snapshots and recovery, and actions never emit application-driven component updates.
- [x] Browser and worker integration tests observe the new contract through existing public worker, transport, processor, and standard-message seams.
- [x] Production browser validation demonstrates both backends, synchronized and independent sessions, and reconnect behavior without new console errors.
- [x] No custom A2UI field, envelope, compatibility transform, worker API alias, or legacy surface-rewrite path is added.
