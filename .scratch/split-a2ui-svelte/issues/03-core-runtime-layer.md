# Issue 03: Core runtime layer

**Status: done** (completed as part of 01)
**Blocked by: 01-core-authoring-layer**

## Delivers

Add property resolution and runtime catalog construction to core:

- `properties.ts` — `ResolveViewValue`, `ResolveViewProperties`, `ResolveDynamicValue`, `SetterProperties` (unchanged, framework-agnostic)
- `runtime-properties.ts` — `toViewProps(props: NodeProps)` (unchanged, uses only `@a2ui/web_core` types)
- `runtime-catalog.ts` — **generic** `createRuntimeCatalog<Definition, ViewType>` returning `Catalog<ViewComponent<ViewType>, FunctionImplementation>`; `RuntimeComponentDefinition`, `RuntimeFunctionDefinition`, `RuntimeCatalogDefinition` interfaces
- Update `index.ts` to re-export `./properties`, `./runtime-properties`, `./runtime-catalog`
- Closure test extended: root & runtime-catalog closures exclude `svelte`, `zod`, `node:fs`

## Verification

```sh
pnpm --filter @sdui/a2ui-core run build
pnpm --filter @sdui/a2ui-core run test
```

Both pass. `toViewProps` converts `NodeProps` to view props. `createRuntimeCatalog<Definition, MyView>()` constructs a typed catalog.
