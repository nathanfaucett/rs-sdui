# 06: Confine nested applications with sandboxed iframes

**What to build:** A workspace user can open an untrusted child application inside a surface slot without giving it access to the parent application's DOM or navigation. Each child retains independent A2UI processing and lifecycle behavior, and the parent and child exchange only standard A2UI messages.

**Blocked by:** 03: Migrate Todo and remove element-scoped commands; Workspace 01: Extract a reusable Todo WASM backend; Workspace 02: Open a dynamically loaded Todo window; Workspace 03: Add and remove WASM backend definitions; Workspace 04: Share and recover runtime sessions; Workspace 05: Reorder windows without reloading applications; Workspace 06: Contain backend loading failures

**Status:** ready-for-agent

- [ ] The application-owned shell surface-slot view mounts untrusted child renderers in sandboxed iframes with separate or opaque origins rather than presenting direct DOM attachment or SharedWorker execution as a security boundary.
- [ ] Same-origin untrusted content never receives the unsafe combination of same-origin access and script execution that would let it remove or bypass its sandbox.
- [ ] A dedicated authenticated frame channel carries only standard A2UI messages; frame identity is checked, and no routing metadata, custom envelope, or management field is added to A2UI.
- [ ] Every child frame owns its message processor, approved catalogs, renderer functions, connection lifecycle, and recovery state, and child surface IDs pass through unchanged.
- [ ] Two child applications can both use the same surface ID without conflicts, while existing backend and session keys determine shared or independent authoritative state.
- [ ] Sandbox and content-security policy deny parent DOM access, top navigation, unsolicited popups, and unused browser capabilities; approved external navigation requires host mediation and user consent without changing A2UI messages.
- [ ] Renderer functions and media cannot bypass the frame's navigation and network policy, and provider credentials or parent-only resources are never exposed to the child.
- [ ] Closing or failing one child releases only that child's frame, connection, processor, listeners, and channel; healthy children and workspace controls remain operational.
- [ ] Moving a surface slot preserves the child connection and runtime, and closing or reopening follows existing snapshot and no-action-replay rules.
- [ ] The reusable web package remains renderer-independent, and iframe ownership stays in the application or renderer adapter rather than A2UI messages.
- [ ] Production browser validation demonstrates duplicate surface IDs, session synchronization and isolation, child failure containment, movement, reopen, rejected incorrect frame sources, blocked parent access, blocked top navigation, and blocked unapproved popups.
- [ ] Relevant workspace checks and production builds pass without new warnings, all preview processes are stopped afterward, and any platform-specific SharedWorker or opaque-origin limits are documented rather than hidden.
