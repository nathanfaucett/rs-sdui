# 04: Reconcile dynamic embedded collections

**What to build:** Parent state can drive a collection of embedded applications. Adding, removing, and reordering configurations mounts and disposes child surfaces declaratively while stable identities preserve child state.

**Blocked by:** 03 — Embed isolated applications through ApplicationHost

**Status:** ready-for-agent

- [x] An embedded declaration inside a typed collection template obtains its stable child identity from a typed item string field.
- [x] New identities mount fresh children, existing identities preserve state, removed identities dispose children, and reordering has no lifecycle effect.
- [x] Identity changes behave as removal plus addition, while duplicate or invalid identities fail with an actionable error.
- [x] Reconciliation validates the complete candidate hierarchy before committing parent state or emitting messages.
- [x] Successful mixed updates emit child deletions, parent data updates, child creations, and the correlated command response in the specified order.
- [x] Failed reconciliation preserves the previous parent state and every existing child without partial updates or a success response.
- [x] Reconnection snapshots contain each currently live child exactly once with its current independent state.
- [x] Public tests cover additions, removals, reordering, identity changes, duplicates, nested collections, failures, and snapshots through the application seam.
- [x] Documentation explains configuration ownership and the single-application-type rule for each embedded collection, and the required validation passes.

## Comments

Implemented typed item identities, dynamic host targets, reusable child definitions, and atomic reconciliation. Public tests cover mixed lifecycle updates, reorder stability, independent child state, nested collections, invalid identities, rollback, and recursive snapshots. Dynamic identities reject separators that cannot be escaped in a standard dynamic-string target.

Validation: `cargo test --workspace --all-features`; `cargo clippy -p sdui --all-targets --all-features`; `cargo check -p sdui --no-default-features`. The no-default-feature check retains the existing dead-code warnings; all-feature validation has no warnings.
