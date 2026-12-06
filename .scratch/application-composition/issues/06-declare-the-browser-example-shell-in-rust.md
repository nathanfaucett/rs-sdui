# 06: Declare the browser example shell in Rust

**What to build:** The complete browser example shell and application composition are declared in Rust. The example demonstrates native inline and isolated embedded applications while TypeScript retains only generic infrastructure.

**Blocked by:** 02 — Inline applications into typed parent slots; 04 — Reconcile dynamic embedded collections; 05 — Embed remote applications through generic adapters

**Status:** ready-for-agent

- [x] Rust owns the page heading, explanatory content, instance collection, backend controls, session editing, desired connectivity, and observed status presentation.
- [x] The example starts with two instances and preserves add/remove, shared-session synchronization, independent sessions, offline/online behavior, and fresh-snapshot recovery.
- [x] The page demonstrates both native inline composition and isolated local or remote embedding without a second command or catalog source.
- [x] Application-specific Svelte shell components and their local instance, transport, and renderer state are removed.
- [x] Remaining TypeScript is limited to generic bootstrap, transport-factory registration, styles, and statically required worker entry modules.
- [x] Superseded high-level authoring and browser-shell APIs are replaced directly without compatibility shims or parallel documentation.
- [x] All affected application, host-client, browser, and protocol guides describe inline, embed, state ownership, and A2UI compliance boundaries.
- [x] Full sequential workspace Rust and TypeScript validation passes without new warnings.
- [x] Production preview verifies required worker and WASM assets, Rust-declared controls, inline and embedded rendering, remote synchronization, offline/online behavior, and reconnection; preview processes are stopped afterward.

## Comments

Implemented the complete Rust browser shell with inline Todo and dynamic remote instances. TypeScript retains only generic bootstrap, transport factories, and worker entry points. Production preview validated inline commands, shared-worker synchronization, independent sessions, session editing on focusout, offline/online recovery, WebSocket backend, and fresh-snapshot reconnection. All preview processes stopped.

Validation: `cargo test --workspace --all-features`; `cargo clippy --workspace --all-targets --all-features`; `pnpm run check`; `pnpm run build`; `pnpm run preview` + Playwriter headless; all preview processes stopped.
