# 03: Migrate Todo and remove element-scoped commands

**What to build:** Every Todo operation uses typed standard A2UI catalog commands. Users keep the same add, edit, complete, reopen, delete, filter, and clear-completed behavior, while clients and tests can invoke any operation without discovering or reproducing a fallback source component ID.

**Blocked by:** 02: Run one Todo command through native and WASM sessions

**Status:** ready-for-agent

- [ ] Add, rename, toggle, delete, filter selection, and clear-completed commands have catalog-declared arguments and generated typed registration with no duplicate handwritten argument schemas.
- [ ] Todo transitions receive typed command arguments rather than reading component-oriented event context, and Rust remains responsible for trimming, ID checks, nonempty titles, and other authoritative validation.
- [ ] Fallback components reference commands through standard function-call actions; dynamic rows use standard child templates and correctly scoped relative item bindings.
- [ ] All Todo commands can execute without a source component and produce the same native and WASM state transitions, data updates, snapshots, and correlated responses.
- [ ] The pre-release high-level registry and authoring path that key Rust transitions by generated source component IDs are removed directly, with no compatibility shim, legacy module, or parallel high-level command API.
- [ ] Low-level standard A2UI event messages and authoring remain available to protocol producers, and official renderer-local input, checks, expressions, and functions retain their existing behavior.
- [ ] Wrong-surface calls, unknown commands, invalid arguments, stale item IDs, failed effects, and serialization failures cannot mutate another session or commit partial state.
- [ ] Shared sessions synchronize every command, independent sessions remain isolated, and reconnection supplies current state without replaying outbound calls.
- [ ] Todo and application tests invoke behavior through standard A2UI messages instead of finding event source IDs in component snapshots; obsolete fixed-handler assertions are replaced rather than preserved.
- [ ] Application and transport guides describe the behavior-first API and standard-only contract, and all workspace Rust, Clippy, TypeScript, build, and required production browser checks pass sequentially without new warnings.
