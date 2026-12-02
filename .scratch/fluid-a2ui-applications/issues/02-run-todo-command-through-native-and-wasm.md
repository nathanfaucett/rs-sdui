# 02: Run one Todo command through native and WASM sessions

**What to build:** A user can add a Todo through a standard A2UI catalog function call in both the native WebSocket and browser WASM backends. A client can also invoke that command directly without a source component, while all existing Todo behavior continues to work during the migration.

**Blocked by:** 01: Execute a catalog command without a source component

**Status:** ready-for-agent

- [ ] `addTodo` uses an application-owned A2UI catalog declaration, generated argument type, generated view call, and typed Rust registration from ticket 01.
- [ ] The native WebSocket and WASM SharedWorker paths execute the same command and produce equivalent ordered standard A2UI updates and correlated responses.
- [ ] Native and WASM execution boundaries accept the complete standard renderer-to-agent message union rather than silently dropping function calls, function responses, or errors.
- [ ] Only declared application commands execute state transitions; unknown functions, wrong surfaces, invalid arguments, and stale or duplicate correlation IDs follow standard validation and error behavior.
- [ ] A direct component-free `addTodo` call updates the authoritative Todo state, and an ordinary fallback Add control invokes the same command without separate behavior implementations.
- [ ] Existing session locks, action queues, ordered broadcasts, late-client snapshots, and independent runtime keys remain intact; no outbound command is replayed during recovery.
- [ ] Failed commands emit no state update and preserve the prior authoritative state, while remaining Todo commands continue through the temporary existing path.
- [ ] Worker application contracts and guides use the actual mount surface argument and standard message names, with no custom routing fields or SDUI envelopes.
- [ ] Focused native, WASM, worker, transport, and browser tests prove direct invocation, fallback invocation, response ordering, error correlation, snapshots, and unchanged existing behavior.
- [ ] Production preview contains the required worker and WASM assets and demonstrates the command through the real browser path; all preview processes are stopped afterward and no new warnings are accepted.
