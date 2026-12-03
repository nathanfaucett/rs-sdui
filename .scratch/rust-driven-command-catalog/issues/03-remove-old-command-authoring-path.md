# 03: Remove the old command-authoring path

**What to build:** Rust-defined view commands become the only high-level application command-authoring path. Remaining tests, examples, and documentation use the new model, while obsolete registration and generation code disappears without compatibility shims.

**Blocked by:** 02: Migrate Todo and its catalog generation to Rust

**Status:** ready-for-agent

- [ ] All remaining high-level application command fixtures, examples, and integration tests use Rust-defined view commands.
- [ ] High-level application catalog injection and JSON-generated command registration methods are removed.
- [ ] JSON-driven generation of application command argument and registration helpers is removed without affecting generated components or renderer functions.
- [ ] Low-level imported-catalog validation and general agent and renderer function processors remain supported and unchanged.
- [ ] Obsolete command fixtures, dependencies, and scripts left unused by the migration are removed.
- [ ] No compatibility adapter, legacy registration module, or parallel high-level authoring API remains.
- [ ] The workspace quick start and application guide describe Rust command definitions, view-owned handlers, collection, export, headless commands, and generated JSON interoperability.
- [ ] Relevant package documentation identifies Rust as the Todo command-catalog source and warns that the checked-in JSON is generated output.
- [ ] The official Basic Catalog generation path and attribution remain intact.
- [ ] Full required workspace Rust and TypeScript validation passes without new warnings, and production browser behavior remains verified.
