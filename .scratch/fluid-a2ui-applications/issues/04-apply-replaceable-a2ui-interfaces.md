# 04: Apply replaceable A2UI interfaces over live Todo sessions

**What to build:** A workspace user can apply, reopen, and roll back a fixture-created A2UI interface revision for Todo. The replacement layout uses the current Todo data and catalog commands from a different component structure without resetting the runtime session or depending on fallback source component IDs.

**Blocked by:** 03: Migrate Todo and remove element-scoped commands; Workspace 01: Extract a reusable Todo WASM backend; Workspace 02: Open a dynamically loaded Todo window; Workspace 03: Add and remove WASM backend definitions; Workspace 04: Share and recover runtime sessions; Workspace 05: Reorder windows without reloading applications; Workspace 06: Contain backend loading failures

**Status:** ready-for-agent

- [ ] An interface revision contains only a backend association, standard A2UI surface identity, catalog identity, and standard components; it contains no current data, executable behavior, custom fields, or state manifest.
- [ ] Projection combines the selected revision with the backend's current standard data model in a fresh official message processor while preserving the backend runtime key and session.
- [ ] A fixture revision changes stable Todo layout and labels and invokes the same typed catalog commands from different components without preserving fallback source IDs or component positions.
- [ ] Initial and later backend data updates reach the projected interface, and standard surface deletion retains its specified behavior.
- [ ] Apply and rollback preserve current todos, renderer synchronization, runtime identity, and independent sessions; renderer-local drafts may reset, but no outbound action or function call is replayed.
- [ ] Closing and reopening projects the selected revision over the latest available snapshot without duplicate surfaces, processors, connections, or mounts.
- [ ] Standard catalog, component, function-call, argument, and current-data validation rejects malformed or incompatible revisions before the live interface changes.
- [ ] Dynamic-list validation requires stable child-template component IDs and relative bindings scoped to their declared list path; positional expanded-row identity is never used as a command contract.
- [ ] Clients require only standard A2UI messages and catalogs, and the web transport remains renderer-independent with no SDUI metadata or compatibility transform.
- [ ] Focused host tests and production browser validation prove apply, reopen, rollback, command execution, shared-session synchronization, independent sessions, runtime preservation, and invalid-revision containment.
- [ ] Workspace documentation replaces source-component compatibility rules with standard catalog command contracts and marks direct DOM surface slots as logical composition only.
