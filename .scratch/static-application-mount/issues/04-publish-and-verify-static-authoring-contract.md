# 04: Publish and verify the static authoring contract

**What to build:** Maintainers and application authors have one documented static-template lifecycle, and the complete native, WASM, browser, and A2A implementation passes integrated release validation.

**Blocked by:** 02: Make browser mount identity single-owned; 03: Mount A2A sessions with explicit surface identity

**Status:** ready-for-agent

- [ ] Quick starts and application guides show only state-independent view templates, mount-supplied surface IDs, generated component IDs, fixed callbacks, and data-only actions.
- [ ] Native, worker, browser, and A2A documentation identify the mount owner for surface identity and do not instruct renderer or transport adapters to rewrite it.
- [ ] Documentation explains that static components still support dynamic data, validation, formatting, visibility, and list membership through standard A2UI bindings and functions.
- [ ] Documentation distinguishes high-level static application authoring from low-level standard `UpdateComponents` protocol support.
- [ ] Examples and tests contain no state-dependent view functions, dynamic structural-diff contract, legacy start terminology, compatibility shim, migration instructions, or parallel runtime version.
- [ ] Workspace Rust tests with all features pass, followed by workspace Clippy for all targets and features with no new warnings.
- [ ] TypeScript checks and the production build pass sequentially with no new warnings.
- [ ] Production Playwriter validation exercises Todo add, edit, complete, reopen, delete, filter, validation, and clear-completed behavior.
- [ ] Production Playwriter validation exercises two synchronized surfaces, independent sessions, reconnect snapshots, stable component definitions, and no application-driven component updates.
- [ ] Production browser validation reports no new console errors, uses the production preview rather than only the development server, and stops all preview processes afterward.
- [ ] Any required formatting uses the configured hook-managed tool without changing versions or generating cache artifacts inside the project.
