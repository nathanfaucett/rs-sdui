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

| Owner                     | Responsibility                                                                                                                                               |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `@sdui/a2ui-svelte`       | Surface/node rendering, processor-scoped embedded-surface hosting, property conversion, Zod 4 authoring, JSON emission, and runtime view/function attachment |
| `@a2ui/web_core`          | Message processing, resolved bindings, checks, function execution, and protocol semantics                                                                    |
| Application               | Catalog documents, view selection, processor registration, transport, persistence, and reconnects                                                            |
| `@sdui/a2ui-svelte-basic` | The standard Basic views and official Basic function executables                                                                                             |

## Entry points

| Import                                    | Purpose                                                                                                                                           | Dependencies                |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------- |
| `@sdui/a2ui-svelte`                       | `A2uiApplication`, `A2uiSurface`, `A2uiNode`, `applicationHostCatalog`, `RemoteApplicationRegistry`, view types, and resolved-property conversion | Svelte and `@a2ui/web_core` |
| `@sdui/a2ui-svelte/authoring`             | Zod 4 definitions, wire helpers, annotations, and property types                                                                                  | Zod 4; no DOM or Node APIs  |
| `@sdui/a2ui-svelte/runtime-catalog`       | Generated JSON to an executable, view-extended SDK `Catalog`                                                                                      | `@a2ui/web_core`; no Zod 4  |
| `@sdui/a2ui-svelte/catalog-json`          | Deterministic emission and file writing                                                                                                           | Zod 4 and Node filesystem   |
| `@sdui/a2ui-svelte/application-host.json` | Generated versioned `ApplicationHost` catalog document                                                                                            | JSON import                 |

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

## Render an application hierarchy

Register the executable Basic and `ApplicationHost` catalogs before processing surfaces, then mount `A2uiApplication` with the processor and root surface ID:

```ts
import { mount } from "svelte";
import { MessageProcessor } from "@a2ui/web_core";
import { basicCatalog } from "@sdui/a2ui-svelte-basic";
import { A2uiApplication, applicationHostCatalog } from "@sdui/a2ui-svelte";

const processor = new MessageProcessor(
  [basicCatalog, applicationHostCatalog],
  undefined,
  {
    unifiedOutbound: true,
    outboundListener,
  },
);
const app = mount(A2uiApplication, {
  target,
  props: { processor, surfaceId: "main" },
});
```

`A2uiApplication` owns one reactive surface registry and its processor subscriptions. It does not own the processor or transport. `ApplicationHost` resolves its string or dynamic-string `targetSurfaceId` through that registry, shows a placeholder while the child is absent, and mounts the existing `A2uiSurface` when `createSurface` arrives. `deleteSurface` removes the child and restores the placeholder. Multiple hosts in one processor resolve independent surfaces without copied models, rewritten bindings, or proxied commands.

The generated `application-host.json` is SDUI infrastructure shared with Rust declarations. Its only component is `ApplicationHost`; it does not define `Surface`. `targetSurfaceId` uses the standard `DynamicString` schema because component references are valid only within one surface. Run `pnpm --filter @sdui/a2ui-svelte generate:application-host` after changing its authoring definition. The build checks that the document is current.

## Render remote applications

Pass a processor-scoped `RemoteApplicationRegistry` to `A2uiApplication`. Each registered factory resolves one backend key and returns a fresh processor, connection, and `done` promise. A Rust remote declaration supplies the application, backend, session, desired `online` state, target surface, and optional status call through the same `ApplicationHost` component used for local embedding:

```ts
const remoteApplications = new RemoteApplicationRegistry();
remoteApplications.register("worker", ({ application, session, surfaceId }) => {
  const transport = workerTransport(application, session);
  return connectMessageProcessor(transport, (outboundListener) =>
    createProcessor(outboundListener),
  );
});
```

The factory contains only generic transport and processor assembly. It has no application-specific views, catalogs, command adapters, or session state. Worker module URLs remain statically analyzable inside the registered factory. SharedWorker names and WebSocket URLs retain session routing.

The host owns every returned resource. Application, backend, session, target, or connectivity changes close the old connection and dispose its processor before a fresh session starts. `online: false` renders a placeholder without connecting. A fresh remote processor receives catalog bootstrap before its first surface, so reconnect snapshots never encounter duplicate surfaces. Local and remote processors never share mutable surface state.

The optional `statusCall` is a plain standard function-call declaration. Observed `connected`, `offline`, or `error` status replaces its `status` argument and goes through the parent processor's ordinary `callAgentFunction` path with the parent surface ID. There is no private status channel or custom envelope. Command implementations remain on their backend. Expected `CANCELLED` status responses during disposal are ignored; other status failures are reported.

For a full reconnect, close the old connection and keep its stale UI while offline. Before the snapshot arrives, unmount the old application, dispose its processor, and create a fresh processor and renderer mount. Register the same runtime catalogs before connecting transport. Apply every message from `Application::snapshot()` only to the fresh processor because the old processor rejects duplicate `createSurface` messages. Do not replay outbound actions because their effects may already have run. The browser example implements this lifecycle in `apps/browser-example/src/main.ts` and its two mount adapters.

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
