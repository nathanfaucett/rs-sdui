# 05: Preview and revalidate A2UI interface drafts

**What to build:** A workspace user can preview an unapplied A2UI interface draft in an isolated session before selecting it. Invalid model- or fixture-produced drafts leave the live interface unchanged, and later backend changes cannot silently redirect or invalidate an exposed projected command.

**Blocked by:** 04: Apply replaceable A2UI interfaces over live Todo sessions

**Status:** ready-for-agent

- [ ] Preview uses an explicit draft-revision override and a separate preview session and runtime key, with no change to the installed backend, selected live revision, or user's live session.
- [ ] A draft consists only of standard A2UI interface content and is validated with official SDK types and catalog schemas before preview or application.
- [ ] Unknown catalogs, components, functions, arguments, current-data paths, and invalid relative template scopes are rejected without changing live state or interface selection.
- [ ] Preview success is not treated as proof that an absent optional path or empty-collection item shape is valid.
- [ ] Optional internally generated JSON Schema may improve validation and LLM prompt context, but it remains an authoring artifact and never becomes a state manifest, message field, sidecar requirement, or second client contract.
- [ ] Closing preview disposes its connection, processor, listeners, mount, and ephemeral configuration exactly once without replaying calls or affecting ordinary windows.
- [ ] Later fallback creation and component updates refresh the fallback interface without silently replacing the selected revision.
- [ ] Later contract changes revalidate every exposed function and binding; affected calls are blocked, a host-owned incompatibility error is shown, and rollback remains available.
- [ ] Invalid output, preview failure, and cancellation leave the selected live interface and current session unchanged, and applying a validated draft still preserves the ordinary backend runtime.
- [ ] Workspace generation and editing guidance uses only A2UI catalogs, components, data models, bindings, and function contracts, with behavior changes assigned to the separate executable-revision and consent path.
- [ ] Deterministic tests and production browser validation cover isolated preview, cleanup, invalid drafts, later incompatibility, cancellation, rollback, and the absence of SDUI-specific protocol data.
