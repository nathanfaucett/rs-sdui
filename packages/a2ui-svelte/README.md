# `@sdui/a2ui-svelte`

Typed A2UI v1.0 catalog authoring and runtime assembly for Svelte 5. One Zod 4 schema defines each component's wire properties, generated JSON Schema, and resolved Svelte view properties.

## Entry points

| Import | Purpose | Dependencies |
| --- | --- | --- |
| `@sdui/a2ui-svelte` | View types and resolved-property conversion | Svelte and `@a2ui/web_core` |
| `@sdui/a2ui-svelte/authoring` | Zod 4 definitions, wire helpers, annotations, and property types | Zod 4; no DOM or Node APIs |
| `@sdui/a2ui-svelte/runtime-catalog` | Generated JSON to an executable, view-extended SDK `Catalog` | `@a2ui/web_core`; no Zod 4 |
| `@sdui/a2ui-svelte/catalog-json` | Deterministic emission and file writing | Zod 4 and Node filesystem |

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
import { operations } from "./operations.js";

const catalog = createRuntimeCatalog(catalogDocument, operations);
```

The adapter calls official `Catalog.fromJson()` and `copyWith()`. Loaded `JsonComponentApi` and `JsonFunctionApi` entries retain their original JSON definitions when views and executables attach, so `catalog.toJson()` preserves the input document. Function execution is adapted with official `createFunctionImplementation`; the generated JSON is not changed.

`toViewProps()` converts official `NodeResolver` properties for a Svelte view. It recursively unwraps `ResolvedBinding`, adds setters only for `WritableBinding`, preserves `NodeAction` and `ComponentNode`, and does not mutate node properties.

## Zod version boundary

Project-owned schemas use **Zod 4 only**. Development pins Zod `4.6.7` for deterministic output. The schemas are canonical; generated JSON is an output, not a TypeScript source of truth.

`@a2ui/web_core` `0.16.1` internally derives **Zod 3** runtime schemas when `Catalog.fromJson()` loads the generated document. This is an SDK implementation detail. Do not author Zod 3 schemas, pass Zod 4 schemas to SDK binders or constructors, or use `validationSchema` as the catalog document.

## Validate

```sh
pnpm --filter @sdui/a2ui-svelte run check
pnpm --filter @sdui/a2ui-svelte test
```
