# Issue 02: Slim `@sdui/a2ui-svelte` to Svelte-only facade

**Status: needs-triage**

## Description
Remove all moved source files from `a2ui-svelte`, add facade re-exports from `@sdui/a2ui-core`, and update its closure test.

## Scope
- Delete from `a2ui-svelte/src/`: `wire.ts`, `annotations.ts`, `catalog-definition.ts`, `emit.ts`, `catalog-json.ts`, `properties.ts`, `runtime-properties.ts`, `runtime-catalog.ts`, `authoring.ts` (original)
- Keep: `A2uiSurface.svelte`, `A2uiNode.svelte`, `A2uiResolvedSurface.svelte`, `signal-value.ts`, `view.ts`
- Add facade files:
  - `authoring.ts` → re-exports core + `defineSvelteComponent` helper
  - `runtime-catalog.ts` → re-exports core `createRuntimeCatalog` + `RuntimeCatalog` type alias
  - `catalog-json.ts` → re-exports core
  - `properties.ts` → re-exports core
  - `index.ts` → exports Svelte components, `toViewProps`, `SvelteView`, `ViewComponent`
- Update `package.json`:
  - Add dependency: `@sdui/a2ui-core: "workspace:*"`
  - Remove `zod` from devDeps (only in tests now)
  - Peer deps: `@a2ui/web_core`, `svelte`
- Update `test/entry-points.test.js`: verify Svelte root closure excludes `zod`, `node:fs`, internal authoring modules

## Acceptance criteria
- `pnpm --filter @sdui/a2ui-svelte run build` succeeds
- `pnpm --filter @sdui/a2ui-svelte run test` passes (closure test)
- `dist/index.js` closure contains no `zod`, no `node:fs`, no authoring source
- Svelte components still render correctly

## Dependencies
- Issue 01 (core package must exist and build)
