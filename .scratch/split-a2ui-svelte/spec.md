# Spec: Split `@sdui/a2ui-svelte` into framework-agnostic core + Svelte package

## 1. Summary

`@sdui/a2ui-svelte` currently bundles four entry points (root, `./authoring`, `./runtime-catalog`, `./catalog-json`) into one package. The authoring and runtime-catalog entries import Svelte types (`SvelteView`, `Component`) via `view.ts`, making them unusable for non-Svelte renderers (React, Solid, vanilla) even though their logic is framework-agnostic.

Split the package into:
- **`@sdui/a2ui-core`** (new) — pure TypeScript, zero Svelte deps. Exports generic authoring, emission, runtime catalog construction, and property resolution APIs.
- **`@sdui/a2ui-svelte`** (slimmed) — Svelte components (`A2uiSurface`, `A2uiNode`, `A2uiResolvedSurface`), reactivity adapter (`signal-value.ts`), and thin facade re-exports from core with Svelte types applied.

All existing consumers (4 packages + app) migrate imports. Build graph and tests update accordingly.

---

## 2. Goals

### 2.1 Primary goals
- Extract all Zod 4 authoring logic (`wire.ts`, `annotations.ts`, `catalog-definition.ts`, `emit.ts`) to core.
- Extract `properties.ts` (ResolveViewProperties) and `runtime-properties.ts` (toViewProps) to core.
- Make `createRuntimeCatalog` in core generic over `ViewType` so non-Svelte renderers can supply their own view type.
- Make `defineComponent` in core generic over `ViewType`; Svelte package specializes it to `SvelteView`.
- Remove Svelte from core's dependency closure — verified by a closure test equivalent to the current `entry-points.test.js`.
- Svelte package becomes a pure consumer of core + Svelte; its root entry stays Svelte-only (no Zod, no Node).

### 2.2 Secondary goals
- Rename decision: `@sdui/a2ui-core` vs `@sdui/a2ui`. Prefer `a2ui-core` to avoid confusion with the external `@a2ui/web_core` SDK.
- Preserve current entry-point shape for consumers (same import paths where possible).
- No API migrations or compat shims — project is unreleased; break freely.
- Validate via existing `pnpm run check` / `pnpm run test` plus new core closure test.

---

## 3. Non-goals
- React/Solid/vanilla renderer packages — out of scope; core merely enables them.
- Versioning or migration tooling — project is unreleased.
- Changing `@a2ui/web_core` or any Rust crate.
- Merging or renaming other `@sdui/a2ui-svelte-*` packages.

---

## 4. Terms

| Term | Definition |
|------|------------|
| **Core** | The new `@sdui/a2ui-core` package. Pure TS, peers `@a2ui/web_core` + optional `zod`. |
| **Svelte package** | The existing `@sdui/a2ui-svelte`, slimmed to Svelte components + facades. |
| **ViewType** | The generic type parameter for a view component (Svelte `Component`, React `ComponentType`, etc.). |
| **Closure test** | A test that traverses the dependency graph of a built entry point and asserts forbidden imports are absent. |

---

## 5. Architecture

### 5.1 New package layout

```
packages/
├── a2ui-core/                    # NEW
│   ├── src/
│   │   ├── index.ts              # Re-exports: authoring, runtime-catalog, catalog-json, properties
│   │   ├── authoring.ts          # defineComponent<View>, defineCatalogComponent, defineFunction, defineCatalog, WireProps, ViewProps<View>
│   │   ├── catalog-definition.ts # CatalogDefinition, CatalogComponent, CatalogFunction, FunctionDefinition (unchanged)
│   │   ├── annotations.ts        # A2uiSchemaAnnotation, externalReference, localDefinition, annotateSchema, mixinReference, objectPropertyNames
│   │   ├── wire.ts               # DataBinding, FunctionCall, DynamicString, ..., CheckRule, Checkable + types
│   │   ├── emit.ts               # Emitter, emitCatalogJson, stringifyCatalogJson
│   │   ├── catalog-json.ts       # writeCatalogJson (node:fs)
│   │   ├── properties.ts         # ResolveViewValue, ResolveViewProperties, ResolveDynamicValue, SetterProperties
│   │   ├── runtime-properties.ts # toViewProps (unchanged)
│   │   ├── runtime-catalog.ts    # createRuntimeCatalog<ViewType> (generic)
│   │   └── view-types.ts         # NEW: generic ViewComponent<ViewType> = ComponentApi & { view: ViewType }
│   ├── test/
│   │   └── entry-points.test.js  # Closure test: root & runtime-catalog exclude zod, node:fs, authoring, svelte
│   ├── package.json              # Exports: ., ./authoring, ./runtime-catalog, ./catalog-json
│   └── tsconfig.json             # Plain tsc build (no svelte-package)
│
├── a2ui-svelte/                  # EXISTING, slimmed
│   ├── src/
│   │   ├── index.ts              # Re-exports: A2uiSurface, A2uiNode, toViewProps, SvelteView, ViewComponent
│   │   ├── A2uiSurface.svelte
│   │   ├── A2uiNode.svelte
│   │   ├── A2uiResolvedSurface.svelte
│   │   ├── signal-value.ts       # Svelte reactivity adapter (unchanged)
│   │   ├── view.ts               # SvelteView, ViewComponent (re-exports core's ViewComponent<SvelteView>)
│   │   ├── authoring.ts          # Re-exports core authoring + defines Svelte-specialized defineComponent
│   │   ├── runtime-catalog.ts    # Re-exports core createRuntimeCatalog<SvelteView>
│   │   ├── catalog-json.ts       # Re-exports core
│   │   └── properties.ts         # Re-exports core
│   ├── test/
│   │   └── entry-points.test.js  # Updated: asserts Svelte package root excludes zod/authoring
│   └── package.json              # Deps: @sdui/a2ui-core (workspace:*), svelte (peer)
```

### 5.2 Key type seams

**Core `view-types.ts` (new):**
```ts
import type { ComponentApi } from "@a2ui/web_core";

export interface ViewComponent<ViewType = unknown> extends ComponentApi {
  readonly view: ViewType;
}
```

**Core `authoring.ts` (generic):**
```ts
import type { ViewComponent } from "./view-types.js";

export interface ComponentDefinition<
  Schema extends z.ZodType = z.ZodType,
  ViewType = unknown,
> {
  readonly name: string;
  readonly schema: Schema;
  readonly view: ViewComponent<ViewType>;   // generic
  ...
}

export type ViewProps<
  Definition extends { readonly schema: z.ZodType },
  ViewType = unknown,
> = ResolveViewProperties<z.output<Definition["schema"]>> & ViewComponent<ViewType>;

export function defineComponent<
  const Schema extends z.ZodType,
  const ViewType,
>(
  definition: ComponentDefinition<Schema, ViewType>
): ComponentDefinition<Schema, ViewType> { return definition; }
```

**Core `runtime-catalog.ts` (generic):**
```ts
export function createRuntimeCatalog<
  const Definition extends CatalogDefinition,
  ViewType,
>(
  document: Record<string, unknown>,
  definition: RuntimeCatalogDefinition<Definition>,
): Catalog<ViewComponent<ViewType>, FunctionImplementation> { ... }
```

**Svelte package `view.ts` (facade):**
```ts
import type { Component } from "svelte";
import type { ViewComponent as CoreViewComponent } from "@sdui/a2ui-core";

export type SvelteView<Props extends Record<string, unknown> = Record<string, unknown>> =
  Component<Props>;

export type ViewComponent = CoreViewComponent<SvelteView>;
```

**Svelte package `authoring.ts` (facade):**
```ts
export {
  defineComponent,
  defineCatalogComponent,
  defineFunction,
  defineCatalog,
  type ComponentDefinition,
  type WireProps,
  type ViewProps,
  ...
} from "@sdui/a2ui-core";

// Svelte-specialized helper
export function defineSvelteComponent<
  const Schema extends z.ZodType,
  const View extends SvelteView<ResolveViewProperties<z.output<Schema>>>,
>(
  definition: Omit<ComponentDefinition<Schema, View>, "view"> & { view: View }
): ComponentDefinition<Schema, View> {
  return defineComponent(definition);
}
```

**Svelte package `runtime-catalog.ts` (facade):**
```ts
export { createRuntimeCatalog } from "@sdui/a2ui-core";
// Type alias for consumers
export type RuntimeCatalog = ReturnType<typeof createRuntimeCatalog<any, SvelteView>>;
```

---

## 6. Migration map (imports)

| Old import | New import (core) | New import (Svelte) | Notes |
|------------|-------------------|---------------------|-------|
| `@sdui/a2ui-svelte/authoring` | `@sdui/a2ui-core/authoring` | `@sdui/a2ui-svelte/authoring` (facade) | Core = generic; Svelte = specialized |
| `@sdui/a2ui-svelte/runtime-catalog` | `@sdui/a2ui-core/runtime-catalog` | `@sdui/a2ui-svelte/runtime-catalog` (facade) | Core = generic `createRuntimeCatalog<View>` |
| `@sdui/a2ui-svelte/catalog-json` | `@sdui/a2ui-core/catalog-json` | `@sdui/a2ui-svelte/catalog-json` (re-export) | Identical |
| `@sdui/a2ui-svelte` (root) | — | `@sdui/a2ui-svelte` | Svelte components + `toViewProps` + `ViewComponent` |
| `@sdui/a2ui-svelte/properties` | `@sdui/a2ui-core/properties` | `@sdui/a2ui-svelte/properties` (re-export) | Identical |
| `@sdui/a2ui-svelte/wire` | `@sdui/a2ui-core/authoring` (re-exports wire) | `@sdui/a2ui-svelte/authoring` | Wire types moved to core authoring |

Consumers update:
- **Non-Svelte authoring / catalog generation** → import from `@sdui/a2ui-core/authoring`, `@sdui/a2ui-core/catalog-json`, `@sdui/a2ui-core/runtime-catalog`.
- **Svelte rendering code** → keep importing from `@sdui/a2ui-svelte` (unchanged surface API).
- **Svelte component authors** → import `defineSvelteComponent` from `@sdui/a2ui-svelte/authoring` (or use core `defineComponent` with explicit `ViewComponent<SvelteView>`).

---

## 7. Build & test changes

### 7.1 `a2ui-core`
- `package.json`: `"type": "module"`, exports `.`, `./authoring`, `./runtime-catalog`, `./catalog-json`, `./properties`. Peer deps: `@a2ui/web_core`, optional `zod`. Dev deps: `@a2ui/web_core`, `zod`, `typescript`, `tsx` (for tests).
- Build: `tsc -p tsconfig.build.json` (plain, like `@sdui/web`). No `svelte-package`.
- `tsconfig.json`: extends base, `module: NodeNext`, `declaration: true`, `outDir: dist`.
- Test: `node --test test/*.test.js` (no Svelte, no happy-dom). Closure test asserts no `svelte` import anywhere in root/runtime-catalog closure.

### 7.2 `a2ui-svelte`
- `package.json`: deps add `@sdui/a2ui-core: "workspace:*"`, remove `zod` from devDeps (only needed in tests). Peer deps: `@a2ui/web_core`, `svelte`.
- Build: unchanged (`svelte-package`).
- Test: closure test updated to verify Svelte package root excludes `zod`, `authoring` (internal), `node:fs`.

### 7.3 Downstream packages
- `a2ui-svelte-basic`, `a2ui-svelte-application`, `a2ui-svelte-application-host`: update `package.json` deps to include `@sdui/a2ui-core` where they use authoring/catalog-json/runtime-catalog directly. Their build scripts already run `pnpm --filter @sdui/a2ui-svelte build`; add `@sdui/a2ui-core` to that filter list.
- `apps/browser-example`: update `build:packages` filter list.

### 7.4 Root scripts
- `pnpm run build` / `check` / `test` — `pnpm -r` handles workspace ordering; no changes needed.

---

## 8. Acceptance criteria

1. **Core closure test passes**: `dist/index.js` and `dist/runtime-catalog.js` dependency closures contain **no** `svelte`, `zod`, `node:fs` (except `./catalog-json`), `authoring` (except `./authoring` entry), `annotations`, `catalog-definition`, `emit`.
2. **Svelte package closure test passes**: `dist/index.js` closure contains **no** `zod`, `node:fs`, `authoring` (internal), `annotations`, `catalog-definition`, `emit`.
3. **All existing tests pass**: `pnpm run test` (workspace) — no regressions in `a2ui-svelte-basic`, `a2ui-svelte-application`, `a2ui-svelte-application-host`, `browser-example`.
4. **TypeScript compiles**: `pnpm run check` — zero errors across workspace.
5. **Production preview works**: `pnpm --filter @sdui/browser-example run preview` + Playwriter validates surfaces render and actions synchronize.
6. **No duplicate Zod versions**: `cargo clippy --workspace --all-targets --all-features` shows no duplicate `zod` version warnings (core pins zod 4.6.7 as optional peer/dev; Svelte package no longer pins zod).

---

## 9. Security and recovery
- No new network access, no new permissions.
- All changes are source-only; built artifacts are ephemeral.
- Rollback: delete `packages/a2ui-core`, revert `a2ui-svelte` to pre-split state, revert consumer `package.json` deps.

---

## 10. Resolved decisions

| Decision | Resolution | Rationale |
|----------|------------|-----------|
| Package name | `@sdui/a2ui-core` | Avoids confusion with external `@a2ui/web_core` |
| `defineComponent` in core | Generic over `ViewType` | Enables non-Svelte renderers; Svelte package specializes |
| `createRuntimeCatalog` in core | Generic over `ViewType` | Same rationale; returns `Catalog<ViewComponent<ViewType>, …>` |
| `ViewComponent` type | Moved to core as `ViewComponent<ViewType>` | Single source of truth; Svelte package aliases to `ViewComponent<SvelteView>` |
| Wire types (`DataBinding`, etc.) | Stay in core `authoring.ts` (re-exported from `wire.ts`) | Pure Zod, no framework deps |
| `catalog-json.ts` | Core entry point `./catalog-json` (Node-only) | Same as before; Svelte package re-exports |
| Build tool for core | Plain `tsc` (like `@sdui/web`) | No Svelte, no `svelte-package` needed |
| Test runner for core | Plain `node --test` | No happy-dom, no Svelte compile hook |
| Consumer migration | Direct import spec changes | Project unreleased; break freely per AGENTS.md |

---

## 11. Implementation sequence

1. Create `packages/a2ui-core/` with `package.json`, `tsconfig.json`, `src/`, `test/`.
2. Move source files to core (see §5.1), adjust imports to be internal (relative).
3. Add generic type parameters to `defineComponent`, `createRuntimeCatalog`, `ViewComponent`.
4. Add `view-types.ts` to core.
5. Write core closure test (`test/entry-points.test.js`).
6. Build core (`pnpm --filter @sdui/a2ui-core run build`), verify closure test passes.
7. Slim `a2ui-svelte`: delete moved files, add facade re-exports, update `package.json` deps.
8. Update Svelte package closure test.
9. Update all downstream `package.json` deps and import paths.
10. Run `pnpm run check` + `pnpm run test` workspace.
11. Run `pnpm --filter @sdui/browser-example run preview` + Playwriter validation.
