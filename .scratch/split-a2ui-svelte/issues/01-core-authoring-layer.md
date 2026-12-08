# Issue 01: Core authoring layer

**Status: needs-triage**
**Blocked by: (none)**

## Delivers
New package `packages/a2ui-core/` with the Zod 4 authoring API:
- `wire.ts` — `DataBinding`, `FunctionCall`, `DynamicString`, `DynamicNumber`, `DynamicBoolean`, `DynamicStringList`, `DynamicValue`, `Child`, `ChildList`, `Action`, `CheckRule`, `Checkable` + output types
- `annotations.ts` — `A2uiSchemaAnnotation`, `externalReference`, `localDefinition`, `annotateSchema`, `mixinReference`, `objectPropertyNames`
- `catalog-definition.ts` — `CatalogDefinition`, `CatalogComponent`, `CatalogFunction`, `FunctionDefinition`, `defineFunction`, `defineCatalog`
- `authoring.ts` — **generic** `defineComponent<Schema, ViewType>`, `defineCatalogComponent`, `ComponentDefinition<Schema, ViewType>`, `WireProps`, `ViewProps<ViewType>`
- `view-types.ts` (new) — generic `ViewComponent<ViewType> = ComponentApi & { view: ViewType }`
- `index.ts` — re-exports `./authoring`, `./runtime-catalog`, `./catalog-json`, `./properties`
- `package.json` — exports `.`, `./authoring`, `./runtime-catalog`, `./catalog-json`, `./properties`; peers `@a2ui/web_core`, optional `zod`
- `tsconfig.json` — plain `tsc` build (extends root base)
- `test/entry-points.test.js` — closure test verifying root & runtime-catalog closures exclude `svelte`, `zod`, `node:fs` (except catalog-json), internal authoring modules

## Verification
```sh
pnpm --filter @sdui/a2ui-core run build
pnpm --filter @sdui/a2ui-core run test
```
Both pass. `dist/` contains `.d.ts`/`.js` for all 5 entry points. No Svelte imports in core source.
