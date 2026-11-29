# 01: Trace schema-generated stories through Storybook

**What to build:** A maintainer can open a package-local Storybook and inspect generated Text, Button, and TextField stories. This thin slice proves the complete workflow from Basic Catalog Zod schemas through deterministic story generation to the real A2UI runtime, including variants, nested children, actions, writable bindings, and Controls.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Storybook development and static-build commands use the Svelte/Vite framework and development-only dependencies aligned with the existing workspace versions.
- [ ] The generator reads Basic Catalog component definitions and Zod schemas directly, parses semantic fixtures through their schemas, and produces deterministic TypeScript CSF stories without the native Svelte CSF addon.
- [ ] Generation and stale-check commands follow the existing catalog-generator convention; repeated generation produces identical output.
- [ ] Text, Button, and TextField have useful base stories and one story per enum value, varying one property at a time rather than generating property combinations.
- [ ] Generated Controls and descriptions match the schemas, including enum options and appropriate primitive or object controls.
- [ ] One shared harness renders source views through `basicCatalog`, a standard `createSurface` message, `MessageProcessor`, and `A2uiSurface`.
- [ ] Button demonstrates a nested Text child and forwards an unchanged A2UI action to Storybook; TextField demonstrates a writable value backed by its data model.
- [ ] Argument replacement and story unmount dispose replaced processors exactly once, while ordinary input edits continue through the current processor and bindings.
- [ ] Stories use only the existing source stylesheet and built-in Storybook layout options. No CSS files, style blocks, custom theme, custom properties, wrapper classes, or view-style changes are introduced.
- [ ] Focused generator tests and production browser checks cover the three components, schema validation, deterministic output, Controls, actions, bindings, and story replacement without duplicating existing view tests.
- [ ] Existing Basic package checks pass without new warnings, and runtime exports, Zod definitions, catalog generation, and published entry points remain unchanged.
