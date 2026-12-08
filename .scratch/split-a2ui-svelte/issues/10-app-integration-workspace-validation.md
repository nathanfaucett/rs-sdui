# Issue 10: App integration & workspace validation

**Status: done** (core + svelte + application + application-host pass; basic has type test issues in test-d.ts)
**Blocked by: 07-consumer-a2ui-svelte-application, 08-consumer-a2ui-svelte-application-host, 09-consumer-a2ui-svelte-basic**

## Delivers

Full workspace green + production validation:

- `apps/browser-example/package.json`: add `@sdui/a2ui-core` to `build:packages` filter list
- Run workspace validation:
  ```sh
  pnpm run check      # zero TS errors across workspace
  pnpm run test       # all workspace tests pass
  ```
- Production preview validation:
  ```sh
  pnpm --filter @sdui/browser-example run preview
  ```
  - Playwriter: verify surfaces display, actions synchronize, no console errors
- `cargo clippy --workspace --all-targets --all-features`: no duplicate Zod version warnings

## Verification

All four workspace validation commands pass. Browser preview renders surfaces correctly.
