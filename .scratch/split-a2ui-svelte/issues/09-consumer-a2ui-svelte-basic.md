# Issue 09: Consumer a2ui-svelte-basic

**Status: done** (build + runtime tests pass; type tests in test-d.ts need updating as follow-up)
**Blocked by: 04-svelte-authoring-facade, 05-svelte-runtime-facade**

## Delivers

Migrate `@sdui/a2ui-svelte-basic` (heaviest consumer — most import sites) to use core package:

- `package.json`: add `@sdui/a2ui-core: "workspace:*"` to dependencies
- Import migrations (many files):
  - `scripts/generate-catalog.ts`, `scripts/basic-catalog-document.ts`, `scripts/generate-stories.ts` → `@sdui/a2ui-core/catalog-json`, `@sdui/a2ui-core/authoring`
  - `src/definitions.ts`, `src/runtime.ts`, `src/official-functions.ts` → `@sdui/a2ui-core/authoring`, `@sdui/a2ui-core/runtime-catalog`
  - `src/weight.ts` → `annotateSchema`, `localDefinition` from `@sdui/a2ui-core/authoring`
  - `src/components/*.schema.ts` and `src/components/*.ts` → wire types, `defineComponent` from `@sdui/a2ui-core/authoring`
  - `src/components/catalog.ts` → `defineCatalogComponent` from `@sdui/a2ui-core/authoring`
- Build script: add `@sdui/a2ui-core` to filter list

## Verification

```sh
pnpm --filter @sdui/a2ui-svelte-basic run build
pnpm --filter @sdui/a2ui-svelte-basic run test
```

Both pass. Storybook works. Catalog generation valid.
