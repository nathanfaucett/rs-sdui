# Issue 05: Svelte runtime facade

**Status: done** (completed as part of 04)
**Blocked by: 03-core-runtime-layer, 04-svelte-authoring-facade**

## Delivers

Complete Svelte package with runtime facades and `ViewComponent` alias:

- `src/view.ts` — `SvelteView<Props> = Component<Props>`; `ViewComponent = CoreViewComponent<SvelteView>` (re-export from `@sdui/a2ui-core`)
- `src/runtime-catalog.ts` — re-exports `createRuntimeCatalog` from core; adds `type RuntimeCatalog = ReturnType<typeof createRuntimeCatalog<any, SvelteView>>`
- `src/properties.ts` — re-exports `ResolveViewProperties`, `ResolveDynamicValue`, `toViewProps` from core
- `src/catalog-json.ts` — re-exports `emitCatalogJson`, `stringifyCatalogJson`, `writeCatalogJson` from core
- `src/index.ts` — exports `A2uiSurface`, `A2uiNode`, `toViewProps`, `SvelteView`, `ViewComponent`
- Update closure test: Svelte root closure excludes `zod`, `node:fs`, internal authoring

## Verification

```sh
pnpm --filter @sdui/a2ui-svelte run build
pnpm --filter @sdui/a2ui-svelte run test
```

Both pass. `createRuntimeCatalog`, `toViewProps`, `ViewComponent` import from `@sdui/a2ui-svelte` and types resolve to Svelte-specialized forms.
