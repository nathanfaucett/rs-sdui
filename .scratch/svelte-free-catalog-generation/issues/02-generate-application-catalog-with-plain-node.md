# 02: Generate the Application catalog with plain Node

**What to build:** Give the Application package the same complete schema-only generation path established for Application Host. Container has one canonical schema and metadata definition, composed with its Svelte view by the existing public component adapter. Application generation runs under plain Node without changing consumer exports, runtime view attachment, or generated JSON.

**Blocked by:** 01 — Generate the Application Host catalog with plain Node.

**Status:** ready-for-agent

- [ ] Container's schema and catalog metadata have one canonical viewless definition.
- [ ] The existing Container component adapter preserves its component, schema, and view exports without duplicating metadata.
- [ ] The Application catalog authoring graph imports only viewless component definitions.
- [ ] Application generation and freshness checks run before package compilation with plain Node and no custom loader.
- [ ] The Application server-generation loader is deleted; unrelated test and development loaders remain unchanged.
- [ ] The generated Application document is byte-identical to its prior version.
- [ ] Published Application JavaScript and declarations contain no relative source `.ts` specifiers.
- [ ] The runtime Application catalog still attaches ContainerView and preserves its public document.
- [ ] Relevant Application and shared authoring checks and builds pass sequentially.
- [ ] No new dependency, public subpath, compatibility shim, or parallel definition is introduced.
