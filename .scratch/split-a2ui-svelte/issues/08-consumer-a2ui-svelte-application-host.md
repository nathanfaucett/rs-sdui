# Issue 08: Consumer a2ui-svelte-application-host

**Status: needs-triage**
**Blocked by: 04-svelte-authoring-facade, 05-svelte-runtime-facade**

## Delivers
Migrate `@sdui/a2ui-svelte-application-host` to use core package:
- `package.json`: add `@sdui/a2ui-core: "workspace:*"` to dependencies
- Import migrations:
  - `scripts/generate-application-host-catalog.ts` → `@sdui/a2ui-core/catalog-json`
  - `src/runtime.ts` → `createRuntimeCatalog` from `@sdui/a2ui-core/runtime-catalog`
  - `src/ApplicationHost.ts`, `src/application-host-catalog.ts`, `src/definitions.ts` → `defineComponent`, `defineCatalog`, wire types from `@sdui/a2ui-core/authoring`
  - `src/application-host.schema.ts` → wire types from `@sdui/a2ui-core/authoring`
- Build script: add `@sdui/a2ui-core` to filter list

## Verification
```sh
pnpm --filter @sdui/a2ui-svelte-application-host run build
pnpm --filter @sdui/a2ui-svelte-application-host run test
```
Both pass. Catalog generation and runtime work.
