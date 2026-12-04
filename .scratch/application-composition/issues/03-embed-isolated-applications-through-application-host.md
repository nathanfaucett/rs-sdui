# 03: Embed isolated applications through ApplicationHost

**What to build:** An application can embed another application as an independent canonical A2UI surface. A generic Svelte `ApplicationHost` renders that child inside the parent while Rust routes its actions and preserves its independent state and lifecycle.

**Blocked by:** 01 — Typed view scopes and template item paths

**Status:** ready-for-agent

- [ ] `embed` mounts a child with independent initial state, commands, catalogs, and a globally unique derived surface ID.
- [ ] Initial messages and snapshots recursively contain every live surface in deterministic parent-before-child order.
- [ ] Standard incoming messages route by `surfaceId`, child updates retain their identity, and close disposes descendants before parents.
- [ ] Recursive catalog export and bootstrap deduplicate identical documents and reject conflicts before partial hierarchy messages are emitted.
- [ ] The shared `ApplicationHost` catalog uses a string or dynamic-string surface reference, does not define `Surface`, and mixes with Basic through standard catalog resolution.
- [ ] The generic Svelte host shows a placeholder while its target is absent, renders the resolved child through the existing surface renderer, and clears it on deletion.
- [ ] Two embedded instances of one application type execute independent actions and retain independent state across snapshots.
- [ ] Inline and embed modes compose recursively beneath the correct nearest state owner.
- [ ] Public Rust and host-client tests assert standard JSON and rendered behavior without inspecting private registries, and the required validation passes.
