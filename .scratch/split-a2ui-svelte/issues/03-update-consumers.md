# Issue 03: Update downstream consumers and build graph

**Status: needs-triage**

## Description
Migrate all 4 dependent packages + app to import from the new core package where appropriate, and update build filter lists.

## Scope

### `a2ui-svelte-basic`
- `package.json`: add `@sdui/a2ui-core: "workspace:*"` to dependencies
- Imports: authoring, catalog-json, runtime-catalog → from `@sdui/a2ui-core/...`
- `scripts/generate-catalog.ts`, `scripts/basic-catalog-document.ts`, `scripts/generate-stories.ts` → update imports
- `src/definitions.ts`, `src/runtime.ts`, `src/official-functions.ts` → update imports
- `src/weight.ts` → update imports (uses `annotateSchema`, `localDefinition`)

### `a2ui-svelte-application`
- `package.json`: add `@sdui/a2ui-core: "workspace:*"` to dependencies
- `scripts/generate-application-catalog.ts` → import from core
- `src/runtime.ts` → import `createRuntimeCatalog` from core
- `src/components/*.ts` (component definitions) → import from core authoring
- Build script: `pnpm --filter @sdui/a2ui-svelte build` → `pnpm --filter @sdui/a2ui-core --filter @sdui/a2ui-svelte build`

### `a2ui-svelte-application-host`
- `package.json`: add `@sdui/a2ui-core: "workspace:*"` to dependencies
- `scripts/generate-application-host-catalog.ts` → import from core
- `src/runtime.ts` → import `createRuntimeCatalog` from core
- `src/ApplicationHost.ts`, `src/application-host-catalog.ts`, `src/definitions.ts` → import from core authoring
- Build script: add `@sdui/a2ui-core` filter

### `apps/browser-example`
- `package.json`: `build:packages` filter list → add `@sdui/a2ui-core`
- Source imports: already use `@sdui/a2ui-svelte` for rendering; no changes needed unless they use authoring directly

## Acceptance criteria
- `pnpm run build` (workspace) succeeds
- `pnpm run check` succeeds (zero TS errors)
- `pnpm run test` (workspace) passes
- `pnpm --filter @sdui/browser-example run preview` + Playwriter validation works

## Dependencies
- Issues 01, 02
