# 06: Declare the browser example shell in Rust

**What to build:** The complete browser example shell and application composition are declared in Rust. The example demonstrates native inline and isolated embedded applications while TypeScript retains only generic infrastructure.

**Blocked by:** 02 — Inline applications into typed parent slots; 04 — Reconcile dynamic embedded collections; 05 — Embed remote applications through generic adapters

**Status:** ready-for-agent

- [ ] Rust owns the page heading, explanatory content, instance collection, backend controls, session editing, desired connectivity, and observed status presentation.
- [ ] The example starts with two instances and preserves add/remove, shared-session synchronization, independent sessions, offline/online behavior, and fresh-snapshot recovery.
- [ ] The page demonstrates both native inline composition and isolated local or remote embedding without a second command or catalog source.
- [ ] Application-specific Svelte shell components and their local instance, transport, and renderer state are removed.
- [ ] Remaining TypeScript is limited to generic bootstrap, transport-factory registration, styles, and statically required worker entry modules.
- [ ] Superseded high-level authoring and browser-shell APIs are replaced directly without compatibility shims or parallel documentation.
- [ ] All affected application, host-client, browser, and protocol guides describe inline, embed, state ownership, and A2UI compliance boundaries.
- [ ] Full sequential workspace Rust and TypeScript validation passes without new warnings.
- [ ] Production preview verifies required worker and WASM assets, Rust-declared controls, inline and embedded rendering, remote synchronization, offline/online behavior, and reconnection; preview processes are stopped afterward.
