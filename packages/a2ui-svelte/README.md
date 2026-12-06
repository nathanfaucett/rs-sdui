# `@sdui/a2ui-svelte`

Typed A2UI v1.0 catalog authoring and runtime assembly for Svelte 5. One Zod 4 schema defines each component's wire properties, generated JSON Schema, and resolved Svelte view properties.

## Installation

For a custom Svelte catalog:

```sh
pnpm add @sdui/a2ui-svelte @a2ui/web_core svelte
pnpm add -D zod@4.6.7
```

Zod 4 is an optional peer and is required only by authoring and Node-only generation code. The root renderer and runtime-catalog entries do not load it. To use the ready-made Basic views and styles, follow `@sdui/a2ui-svelte-basic/README.md`.

## Ownership

| Owner                     | Responsibility                                                                                                    |
| ------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `@sdui/a2ui-svelte`       | Surface/node rendering, property conversion, Zod 4 authoring, JSON emission, and runtime view/function attachment |
| `@a2ui/web_core`          | Message processing, resolved bindings, checks, function execution, and protocol semantics                         |
| Application               | Catalog documents, view selection, processor registration, transport, persistence, and reconnects                 |
| `@sdui/a2ui-svelte-basic` | The standard Basic views and official Basic function executables                                                  |

## Entry points

| Import                              | Purpose                                                                 | Dependencies                |
| ----------------------------------- | ----------------------------------------------------------------------- | --------------------------- |
| `@sdui/a2ui-svelte`                 | `A2uiSurface`, `A2uiNode`, view types, and resolved-property conversion | Svelte and `@a2ui/web_core` |
| `@sdui/a2ui-svelte/authoring`       | Zod 4 definitions, wire helpers, annotations, and property types        | Zod 4; no DOM or Node APIs  |
| `@sdui/a2ui-svelte/runtime-catalog` | Generated JSON to an executable, view-extended SDK `Catalog`            | `@a2ui/web_core`; no Zod 4  |
| `@sdui/a2ui-svelte/catalog-json`    | Deterministic emission and file writing                                 | Zod 4 and Node filesystem   |

The root and runtime entry points do not import authoring code, Zod 4, or Node modules. Keep `./catalog-json` in build scripts and other Node-only code.

## Author a catalog

```ts
import { z } from "zod";
import {
  Action,
  DynamicNumber,
  DynamicString,
  defineCatalog,
  defineComponent,
  defineFunction,
  type ViewProps,
  type WireProps,
} from "@sdui/a2ui-svelte/authoring";
import MetricCardView from "./MetricCardView.svelte";

const MetricCard = defineComponent({
  name: "MetricCard",
  schema: z.object({
    label: DynamicString,
    value: DynamicNumber,
    action: Action,
  }),
  view: MetricCardView,
});

const double = defineFunction({
  name: "double",
  schema: z.object({ value: DynamicNumber }),
  returnType: "number",
  execute: ({ value }) => value * 2,
});

export const operations = defineCatalog({
  catalogId: "https://example.com/catalogs/operations.json",
  title: "Operations",
  components: [MetricCard],
  functions: [double],
});

type MetricWire = WireProps<typeof MetricCard>;
type MetricView = ViewProps<typeof MetricCard>;
```

`defineComponent` retains the exact schema and view types. `WireProps` is the Zod input type. `ViewProps` maps dynamic values to resolved primitives, actions to `NodeAction`, and children to live `ComponentNode` values. Writable bindings add optional `set<Property>` functions; read-only bindings add none.

Wire helpers include `DataBinding`, `FunctionCall`, `DynamicString`, `DynamicNumber`, `DynamicBoolean`, `DynamicStringList`, `DynamicValue`, `Child`, `ChildList`, `Action`, `CheckRule`, and `Checkable`. Bindings accept `path` or `@path`; calls accept `call` or `@call`. Unconstrained arrays use `unknown[]`, not `any[]`.

Use `externalReference`, `localDefinition`, and `annotateSchema` for A2UI-specific emission rules. Annotations cover external common-type references, local `$defs`, `allOf` mixins and conditions, required order, closure keywords, and extra schema metadata. Unsupported Zod constructs fail with a catalog path.

## Generate JSON in Node

```ts
import { writeCatalogJson } from "@sdui/a2ui-svelte/catalog-json";
import { operations } from "./operations.js";

await writeCatalogJson("catalog.json", operations);
```

`emitCatalogJson` returns a fresh document. `stringifyCatalogJson` returns two-space JSON with a final newline. Component, function, and definition order follows the authoring definition and is byte-stable across repeated generation.

## Load the runtime catalog

```ts
import { createRuntimeCatalog } from "@sdui/a2ui-svelte/runtime-catalog";
import catalogDocument from "./catalog.json" with { type: "json" };
import MetricCardView from "./MetricCardView.svelte";

const catalog = createRuntimeCatalog(catalogDocument, {
  catalogId: "https://example.com/catalogs/operations.json",
  components: [{ name: "MetricCard", view: MetricCardView }],
  functions: [
    {
      name: "double",
      execute: ({ value }: { value: number }) => value * 2,
    },
  ],
});
```

This browser module imports only JSON, views, and executable functions. It does not import the Zod 4 `operations` authoring definition. Share pure function implementations between authoring and runtime modules when required.

The adapter calls official `Catalog.fromJson()` and `copyWith()`. Loaded `JsonComponentApi` and `JsonFunctionApi` subclasses retain their original JSON definitions when views and executables attach, so `catalog.toJson()` preserves the input document. SDK 0.16.1 does not export `copyLoadedDefinition`; the official loaded-entry constructors perform that definition registration. Function execution is adapted with official `createFunctionImplementation`; the generated JSON is not changed.

`toViewProps()` converts official `NodeResolver` properties for a Svelte view. It recursively unwraps `ResolvedBinding`, adds setters only for `WritableBinding`, preserves `NodeAction` and `ComponentNode`, and does not mutate node properties.

## Render a surface

```svelte
<script lang="ts">
  import { A2uiSurface } from "@sdui/a2ui-svelte";
  import type { SurfaceModel } from "@a2ui/web_core";
  import type { ViewComponent } from "@sdui/a2ui-svelte";

  let { surface }: { surface?: SurfaceModel<ViewComponent> } = $props();
</script>

<A2uiSurface {surface} />
```

The application owns the `MessageProcessor`, catalog registration, transport, surface selection, and reconnection. `A2uiSurface` creates one official `NodeResolver` for the current surface and disposes it on replacement or unmount. `undefined` renders nothing.

For SDUI-owned local and remote application composition, use `@sdui/a2ui-svelte-application-host`. That separate package owns the custom `ApplicationHost` catalog and its Svelte views; `ApplicationHost` is not an official A2UI component.

`A2uiNode` dispatches through `node.impl.view`, never a global component-name registry. It keys each view by `node.id`, so a replaced protocol instance resets local view state. Pending, unknown-type, cyclic, and disposed nodes render nothing.

A view receives converted resolved properties. It renders child `ComponentNode` values recursively:

```svelte
<script>
  import { A2uiNode } from "@sdui/a2ui-svelte";

  let { child, children = [] } = $props();
</script>

{#if child}
  <A2uiNode node={child} />
{/if}
{#each children as childNode (childNode.id)}
  <A2uiNode node={childNode} />
{/each}
```

The signal adapter uses Svelte `createSubscriber` with official `effect`, `getValue`, and `peekValue` calls. It does not change the SDK global signal implementation. Subscriptions stop on replacement and unmount. The resolver retains ownership of nodes and binders; unmounting a view does not dispose them.

## Zod version boundary

Project-owned schemas use **Zod 4 only**. Development pins Zod `4.6.7` for deterministic output. The schemas are canonical; generated JSON is an output, not a TypeScript source of truth.

`@a2ui/web_core` `0.16.1` internally derives **Zod 3** runtime schemas when `Catalog.fromJson()` loads the generated document. This is an SDK implementation detail. Do not author Zod 3 schemas, pass Zod 4 schemas to SDK binders or constructors, or use `validationSchema` as the catalog document.

## Validate

```sh
pnpm --filter @sdui/a2ui-svelte run check
pnpm --filter @sdui/a2ui-svelte test
```
