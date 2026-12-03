# 03: Remove the old command-authoring path

**What to build:** Rust-defined view commands become the only high-level application command-authoring path. Remaining tests, examples, and documentation use the new model, while obsolete registration and generation code disappears without compatibility shims.

**Blocked by:** 02: Migrate Todo and its catalog generation to Rust

**Status:** ready-for-agent

- [x] All remaining high-level application command fixtures, examples, and integration tests use Rust-defined view commands.
- [x] High-level application catalog injection and JSON-generated command registration methods are removed.
- [x] JSON-driven generation of application command argument and registration helpers is removed without affecting generated components or renderer functions.
- [x] Low-level imported-catalog validation and general agent and renderer function processors remain supported and unchanged.
- [x] Obsolete command fixtures, dependencies, and scripts left unused by the migration are removed.
- [x] No compatibility adapter, legacy registration module, or parallel high-level authoring API remains.
- [x] The workspace quick start and application guide describe Rust command definitions, view-owned handlers, collection, export, headless commands, and generated JSON interoperability.
- [x] Relevant package documentation identifies Rust as the Todo command-catalog source and warns that the checked-in JSON is generated output.
- [x] The official Basic Catalog generation path and attribution remain intact.
- [x] Full required workspace Rust and TypeScript validation passes without new warnings, and production browser behavior remains verified.

## Comments

Implemented and validated on `integration/rust-driven-command-catalog`.

Validation passed:

- `cargo fmt --all -- --check`
- `cargo test --workspace --all-features`
- `cargo clippy --workspace --all-targets --all-features`
- `pnpm run check`
- `pnpm run build`
- Final production preview through Playwriter headless Chrome: both Todo surfaces rendered and an added Todo synchronized between them.
- Final assets included `application-worker-B1BghA9M.js` and `browser_bg-t9Nb-owD.wasm`.
- Preview server, native server, and browser session were stopped after validation.
- `git diff --check` passed.

The `change-review` skill was not available in this environment. The final diff was reviewed directly against `CODING_STANDARDS.md`.
