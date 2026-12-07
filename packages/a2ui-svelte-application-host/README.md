# `@sdui/a2ui-svelte-application-host`

SDUI-owned local and remote application composition for Svelte 5. This package contains the custom `ApplicationHost` catalog, its Svelte views, and processor-scoped remote transport adapters. `ApplicationHost` is not an official A2UI component. Every application root remains a canonical A2UI `Surface` created by `createSurface`.

The generic Svelte surface renderer, node renderer, catalog authoring, and runtime helpers remain in `@sdui/a2ui-svelte`.

## Installation

```sh
pnpm add @sdui/a2ui-svelte-application-host @sdui/a2ui-svelte @a2ui/web_core svelte
pnpm add -D zod@4.6.7
```

Zod 4 is required only when changing the host catalog authoring definition. The root runtime entry does not load it.

## Render an application hierarchy

Register executable Basic and `ApplicationHost` catalogs before processing surfaces, then mount `A2uiApplication` with the processor and root surface ID:

```ts
import { mount } from "svelte";
import { MessageProcessor } from "@a2ui/web_core";
import { basicCatalog } from "@sdui/a2ui-svelte-basic";
import {
  A2uiApplication,
  applicationHostCatalog,
} from "@sdui/a2ui-svelte-application-host";

const processor = new MessageProcessor(
  [basicCatalog, applicationHostCatalog],
  undefined,
  { unifiedOutbound: true, outboundListener },
);
const app = mount(A2uiApplication, {
  target,
  props: { processor, surfaceId: "main" },
});
```

`A2uiApplication` owns one reactive surface registry and its processor subscriptions. It does not own the processor or transport. `ApplicationHost` resolves its string or dynamic-string `targetSurfaceId` through that registry, shows a placeholder while the child is absent, and mounts the base `A2uiSurface` when `createSurface` arrives. `deleteSurface` removes the child and restores the placeholder. Multiple hosts in one processor resolve independent surfaces without copied models, rewritten bindings, or proxied commands.

The generated root `catalog.json` is SDUI infrastructure shared with Rust declarations and exported as `@sdui/a2ui-svelte-application-host/catalog.json`. Its catalog ID is the GitHub Raw URL for that file. Its only component is `ApplicationHost`; it does not define `Surface`. `targetSurfaceId` uses the standard `DynamicString` schema because component references are valid only within one surface. Run `pnpm --filter @sdui/a2ui-svelte-application-host generate:application-host` after changing its authoring definition. The build checks that the document is current.

## Render remote applications

Pass a processor-scoped `RemoteApplicationRegistry` to `A2uiApplication`. Each registered factory resolves one backend key and returns a fresh processor, connection, and `done` promise. A Rust remote declaration supplies application, backend, session, desired `online` state, target surface, optional instance identity, and optional status call through the same `ApplicationHost` component used for local embedding:

```ts
const remoteApplications = new RemoteApplicationRegistry();
remoteApplications.register("worker", ({ application, session }) => {
  const transport = workerTransport(application, session);
  return connectMessageProcessor(transport, (outboundListener) =>
    createProcessor(outboundListener),
  );
});
```

The factory contains only generic transport and processor assembly. It has no application-specific views, catalogs, command adapters, or session state. Worker module URLs remain statically analyzable inside the registered factory. SharedWorker names and WebSocket URLs retain session routing.

The host owns every returned resource. Application, backend, session, target, or connectivity changes close the old connection and dispose its processor before a fresh session starts. Session edits made through a bound input are held during focus and applied on focusout. `online: false` renders a placeholder without connecting. A fresh remote processor receives catalog bootstrap before its first surface, so reconnect snapshots never encounter duplicate surfaces. Local and remote processors never share mutable surface state.

The optional `statusCall` is a plain standard function-call declaration. Observed `connected`, `offline`, or `error` status replaces its `status` argument and goes through the parent processor's ordinary `callAgentFunction` path with the parent surface ID. Declared `id`, `application`, `backend`, `session`, and `online` arguments receive their resolved host values; other arguments are preserved. Desired connectivity remains distinct from observed status. There is no private status channel or custom envelope. Command implementations remain on their backend. Expected `CANCELLED` status responses during disposal are ignored; other status failures are reported.

For a full reconnect, close the old connection and keep its stale UI while offline. Before the snapshot arrives, unmount the old application, dispose its processor, and create a fresh processor and renderer mount. Register the same runtime catalogs before connecting transport. Apply snapshots only to the fresh processor because the old processor rejects duplicate `createSurface` messages. Do not replay outbound actions because their effects may already have run.

## Validate

```sh
pnpm --filter @sdui/a2ui-svelte-application-host run check
pnpm --filter @sdui/a2ui-svelte-application-host test
```
