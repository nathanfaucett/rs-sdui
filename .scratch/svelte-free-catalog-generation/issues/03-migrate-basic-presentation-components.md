# 03: Migrate Basic presentation components to schema-only adapters

**What to build:** Migrate Text, Image, Icon, Video, AudioPlayer, and Divider to canonical schema-only definitions composed with their existing Svelte views by public component adapters. The Basic catalog uses the viewless definitions for these components while remaining components can still use the old arrangement. Catalogs, stories, public exports, rendering, and package artifacts retain their current contracts.

**Blocked by:** 01 — Generate the Application Host catalog with plain Node.

**Status:** ready-for-agent

- [ ] Each of the six components has one canonical schema and metadata definition with no Svelte import.
- [ ] Each existing public component module composes its canonical definition with the existing view and preserves component, schema, view, and auxiliary exports.
- [ ] The Basic catalog uses viewless definitions for all six migrated components without duplicating names, schemas, constraints, or metadata.
- [ ] Generated catalog and Storybook outputs are byte-identical to their prior versions.
- [ ] Existing component subpaths and authoring exports retain their public behavior and type inference.
- [ ] Browser runtime entries continue to exclude Zod authoring and Node-only modules.
- [ ] Package-artifact checks reject relative source `.ts` specifiers in published JavaScript and declarations.
- [ ] Relevant Basic schema, catalog, Storybook, rendering, and package tests pass.
- [ ] The Basic generation loader remains available for unmigrated components; test-only loaders are unchanged.
- [ ] No component implementation, generated document, dependency, or public export map changes.
