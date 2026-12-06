# 04: Migrate Basic layout components to schema-only adapters

**What to build:** Extend the Basic migration through Row, Column, List, Card, Tabs, and Modal. Each component receives a canonical schema-only definition and retains its existing Svelte-facing component adapter. The catalog, generated stories, public types, child rendering, and runtime catalogs remain unchanged.

**Blocked by:** 03 — Migrate Basic presentation components to schema-only adapters.

**Status:** completed

- [x] Each of the six layout components has one canonical schema and metadata definition with no Svelte import.
- [x] Each existing public component adapter preserves its component, schema, view, and auxiliary exports without duplicating metadata.
- [x] The Basic catalog uses viewless definitions for every migrated presentation and layout component.
- [x] Generated catalog and Storybook outputs are byte-identical to their prior versions.
- [x] Existing component subpaths, authoring exports, wire-property types, and resolved-view types remain compatible.
- [x] Child and template rendering behavior remains unchanged for Row, Column, List, Card, Tabs, and Modal.
- [x] Published JavaScript and declarations contain no relative source `.ts` specifiers.
- [x] Relevant Basic schema, catalog, Storybook, rendering, and package tests pass.
- [x] Browser runtime entries continue to exclude Zod authoring and Node-only modules.
- [x] No component implementation, generated document, dependency, or public export map changes.
