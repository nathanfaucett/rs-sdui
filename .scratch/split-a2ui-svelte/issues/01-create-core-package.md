# Issue 01: Create `@sdui/a2ui-core` package

**Status: needs-triage**

## Description
Create the new framework-agnostic core package containing all authoring, emission, and runtime catalog logic extracted from `@sdui/a2ui-svelte`.

## Scope
- New directory: `packages/a2ui-core/`
- `package.json` with exports: `.`, `./authoring`, `./runtime-catalog`, `./catalog-json`, `./properties`
- `tsconfig.json` extending root base, plain `tsc` build
- Source files moved from `a2ui-svelte/src/`:
  - `wire.ts`, `annotations.ts`, `catalog-definition.ts`, `emit.ts`
  - `properties.ts`, `runtime-properties.ts`
  - `runtime-catalog.ts` (made generic over `ViewType`)
  - New `view-types.ts` with generic `ViewComponent<ViewType>`
  - `authoring.ts` (made generic, re-exports wire types)
  - `catalog-json.ts` (re-exports emit + `writeCatalogJson`)
  - `index.ts` re-exporting all entry points
- Closure test: `test/entry-points.test.js` verifying root & runtime-catalog closures exclude `svelte`, `zod`, `node:fs` (except catalog-json), authoring modules

## Acceptance criteria
- `pnpm --filter @sdui/a2ui-core run build` succeeds
- `pnpm --filter @sdui/a2ui-core run test` passes (closure test)
- `dist/` contains `.d.ts` and `.js` for all 5 entry points
- No Svelte imports anywhere in core source

## Dependencies
- None (first issue)
