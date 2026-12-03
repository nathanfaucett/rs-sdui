# 02: Migrate Todo and its catalog generation to Rust

**What to build:** All Todo commands are defined beside their Rust views and drive runtime registration plus the checked-in browser catalog. The central Rust registration list and TypeScript command definitions are removed. Native, WASM, and browser hosts retain their current standard messages and behavior.

**Blocked by:** 01: Add Rust-defined view commands

**Status:** ready-for-agent

- [ ] Add, rename, toggle, delete, filter, and clear-completed commands use Rust argument definitions and view-owned typed handlers.
- [ ] Repeated Complete/Reopen and filter actions reuse shared handler values without duplicate registrations or order-dependent dispatch.
- [ ] List-template commands retain their relative ID and title bindings and are collected without depending on expanded component identity.
- [ ] The Todo application constructor no longer loads an application command catalog or calls a central command-registration function.
- [ ] Rust command argument deserialization handles unsigned IDs and malformed values without the previous application-specific floating-point conversion helper.
- [ ] A Rust generation command evaluates the same Todo view definitions and deterministically writes the standard schema-only JSON artifact consumed by non-Rust hosts.
- [ ] The generation command's check mode fails for stale output and needs no browser, WASM runtime, network access, or TypeScript command definitions.
- [ ] Todo package scripts delegate catalog generation and staleness checking to the Rust command.
- [ ] The Todo TypeScript command catalog, placeholder execution stubs, TypeScript-to-JSON generation, and Todo command catalog input to Rust code generation are removed.
- [ ] The browser catalog adapter consumes the Rust-generated artifact without becoming a parallel source of truth.
- [ ] Existing Todo tests confirm unchanged command names, argument schemas, action JSON, state updates, validation failures, rollback, snapshots, and direct component-free dispatch.
- [ ] Existing native transport and browser integration tests confirm unchanged command envelopes, synchronization, and recovery behavior.
- [ ] Required workspace Rust and TypeScript checks pass, and the production browser build is validated because generated catalog and bundle inputs changed.
