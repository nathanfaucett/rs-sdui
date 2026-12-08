# Issue 04: Svelte authoring facade

**Status: needs-triage**
**Blocked by: 01-core-authoring-layer**

## Delivers
Slim `@sdui/a2ui-svelte` to Svelte-only authoring facade:
- Delete from `src/`: `wire.ts`, `annotations.ts`, `catalog-definition.ts`, `authoring.ts` (original), `emit.ts`, `catalog-json.ts`, `properties.ts`, `runtime-properties.ts`, `runtime-catalog.ts`
- Keep: `A2uiSurface.svelte`, `A2uiNode.svelte`, `A2uiResolvedSurface.svelte`, `signal-value.ts`, `view.ts`
- Add `src/authoring.ts` facade:
  - Re-exports all from `@sdui/a2ui-core/authoring`
  - Adds `defineSvelteComponent<Schema, View extends SvelteView<ResolveViewProperties<z.output<Schema>>>>(definition)` returning `ComponentDefinition<Schema, View>`
- Update `package.json`: add `@sdui/a2ui-core: "workspace:*"` dependency; remove `zod` from devDeps (tests only)
- Update `test/entry-points.test.js`: Svelte root closure excludes `zod`, `node:fs`, internal authoring modules (`annotations`, `catalog-definition`, `emit`, `wire`)

## Verification
```sh
pnpm --filter @sdui/a2ui-svelte run build
pnpm --filter @sdui/a2ui-svelte run test
```
Both pass. `defineSvelteComponent` resolves to `ComponentDefinition<Schema, SvelteView>`.
