# Issue 06: Svelte components integration

**Status: done** (verified via 04 tests)
**Blocked by: 05-svelte-runtime-facade**

## Delivers

Verify Svelte components work with new facades:

- `A2uiSurface.svelte` imports `SurfaceModel`, `ViewComponent` from `@sdui/a2ui-svelte`, `A2uiResolvedSurface`, `NodeResolver` from `@a2ui/web_core`
- `A2uiResolvedSurface.svelte` imports `ComponentNode`, `ViewComponent` from `@sdui/a2ui-svelte`, `toViewProps` from `@sdui/a2ui-svelte`, `SignalValue` from local `signal-value.ts`
- `A2uiNode.svelte` imports `ComponentNode`, `ViewComponent` from `@sdui/a2ui-svelte`, `toViewProps`, `SignalValue`
- `signal-value.ts` unchanged (Svelte reactivity adapter)
- All existing `a2ui-svelte` tests pass (`surface-setup.test.js`, `renderer.test.js`, `renderer.test-d.ts`, etc.)

## Verification

```sh
pnpm --filter @sdui/a2ui-svelte run build
pnpm --filter @sdui/a2ui-svelte run test
```

All tests pass. Components render in isolation (manual or via existing test fixtures).
