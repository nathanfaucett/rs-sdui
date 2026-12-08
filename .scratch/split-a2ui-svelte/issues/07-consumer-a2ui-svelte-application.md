# Issue 07: Consumer a2ui-svelte-application

**Status: needs-triage**
**Blocked by: 04-svelte-authoring-facade, 05-svelte-runtime-facade**

## Delivers
Migrate `@sdui/a2ui-svelte-application` to use core package:
- `package.json`: add `@sdui/a2ui-core: "workspace:*"` to dependencies
- Import migrations:
  - `scripts/generate-application-catalog.ts` → `@sdui/a2ui-core/catalog-json`
  - `src/runtime.ts` → `createRuntimeCatalog` from `@sdui/a2ui-core/runtime-catalog`
  - `src/components/*.ts` (component definitions) → `defineComponent`, wire types from `@sdui/a2ui-core/authoring`
  - `src/definitions.ts` → `defineCatalog`, `CatalogDefinition` from `@sdui/a2ui-core/authoring`
- Build script: `pnpm --filter @sdui/a2ui-core --filter @sdui/a2ui-svelte build && pnpm run generate:application && ...`

## Verification
```sh
pnpm --filter @sdui/a2ui-svelte-application run build
pnpm --filter @sdui/a2ui-svelte-application run test
```
Both pass. Generated `catalog.json` valid. Runtime catalog loads and renders.
