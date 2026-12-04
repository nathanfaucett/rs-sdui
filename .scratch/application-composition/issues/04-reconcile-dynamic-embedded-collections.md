# 04: Reconcile dynamic embedded collections

**What to build:** Parent state can drive a collection of embedded applications. Adding, removing, and reordering configurations mounts and disposes child surfaces declaratively while stable identities preserve child state.

**Blocked by:** 03 — Embed isolated applications through ApplicationHost

**Status:** ready-for-agent

- [ ] An embedded declaration inside a typed collection template obtains its stable child identity from a typed item string field.
- [ ] New identities mount fresh children, existing identities preserve state, removed identities dispose children, and reordering has no lifecycle effect.
- [ ] Identity changes behave as removal plus addition, while duplicate or invalid identities fail with an actionable error.
- [ ] Reconciliation validates the complete candidate hierarchy before committing parent state or emitting messages.
- [ ] Successful mixed updates emit child deletions, parent data updates, child creations, and the correlated command response in the specified order.
- [ ] Failed reconciliation preserves the previous parent state and every existing child without partial updates or a success response.
- [ ] Reconnection snapshots contain each currently live child exactly once with its current independent state.
- [ ] Public tests cover additions, removals, reordering, identity changes, duplicates, nested collections, failures, and snapshots through the application seam.
- [ ] Documentation explains configuration ownership and the single-application-type rule for each embedded collection, and the required validation passes.
