# 04: Migrate Basic layout components to schema-only adapters

**What to build:** Extend the Basic migration through Row, Column, List, Card, Tabs, and Modal. Each component receives a canonical schema-only definition and retains its existing Svelte-facing component adapter. The catalog, generated stories, public types, child rendering, and runtime catalogs remain unchanged.

**Blocked by:** 03 — Migrate Basic presentation components to schema-only adapters.

**Status:** ready-for-agent

- [ ] Each of the six layout components has one canonical schema and metadata definition with no Svelte import.
- [ ] Each existing public component adapter preserves its component, schema, view, and auxiliary exports without duplicating metadata.
- [ ] The Basic catalog uses viewless definitions for every migrated presentation and layout component.
- [ ] Generated catalog and Storybook outputs are byte-identical to their prior versions.
- [ ] Existing component subpaths, authoring exports, wire-property types, and resolved-view types remain compatible.
- [ ] Child and template rendering behavior remains unchanged for Row, Column, List, Card, Tabs, and Modal.
- [ ] Published JavaScript and declarations contain no relative source `.ts` specifiers.
- [ ] Relevant Basic schema, catalog, Storybook, rendering, and package tests pass.
- [ ] Browser runtime entries continue to exclude Zod authoring and Node-only modules.
- [ ] No component implementation, generated document, dependency, or public export map changes.
