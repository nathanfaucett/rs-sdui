# Issue 02: Core emission layer

**Status: done** (completed as part of 01)
**Blocked by: 01-core-authoring-layer**

## Delivers

Add JSON Schema emission to core:

- `emit.ts` — `Emitter` class, `emitCatalogJson`, `stringifyCatalogJson` (unchanged logic, now internal to core)
- `catalog-json.ts` — re-exports `emitCatalogJson`, `stringifyCatalogJson`; adds `writeCatalogJson` (Node `fs` write)
- Update `index.ts` to re-export `./catalog-json`
- Closure test extended: root closure excludes `emit`, `annotations`, `catalog-definition`; runtime-catalog closure same; only `./catalog-json` closure may contain `node:fs`

## Verification

```sh
pnpm --filter @sdui/a2ui-core run build
pnpm --filter @sdui/a2ui-core run test
```

Both pass. `emitCatalogJson(definition)` produces valid A2UI v1.0 JSON. `writeCatalogJson(path, definition)` writes file.
