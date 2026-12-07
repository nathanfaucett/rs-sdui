# `@sdui/web`

Renderer-independent processor connections, browser transports, and SharedWorker synchronization for standard A2UI v1.0 messages.

This package does not mount components, create renderer elements, or depend on a UI framework. Use React, Svelte, Lit, native elements, or another A2UI-compatible renderer. The browser example mounts `@sdui/a2ui-svelte-basic`; other applications own their renderer adapters.

## Transport

Every connection exposes inbound messages as an `AsyncIterable` and accepts standard outbound renderer messages. A runtime can send one JSON array of standard catalog documents before its first A2UI message; the optional `connection.catalogs` promise exposes that bootstrap. Worker names and transport URLs route sessions; they do not own or rewrite A2UI surface identity:

```ts
import { SharedWorkerTransport } from "@sdui/web";

const transport = new SharedWorkerTransport(
  () =>
    new SharedWorker(new URL("./application-worker.ts", import.meta.url), {
      type: "module",
      name: "my-application",
    }),
);
const connection = transport.connect();

for await (const message of connection.messages) {
  renderer.processMessages(message);
}

connection.send(rendererMessage);
```

Keep the worker URL inline in the `SharedWorker` constructor as shown. Vite requires this statically analyzable form to emit the worker and its WASM assets.

`webSocketConnection` adapts an application-owned WebSocket to the same contract. After optional catalog bootstrap, each text frame contains one standard A2UI JSON message:

```ts
import { webSocketConnection } from "@sdui/web";

const socket = new WebSocket("wss://example.com/ws?session=my-session");
const transport = { connect: () => webSocketConnection(socket) };
const connection = transport.connect();
```

The application creates and authenticates the socket. The returned connection owns that socket until it closes. Each connection represents one WebSocket attempt and never reconnects. Use the URL for application session routing. Do not add custom fields to A2UI messages.

`SseTransport` receives standard messages through server-sent events and sends renderer messages through HTTP POST:

```ts
import { SseTransport } from "@sdui/web/sse";

const transport = new SseTransport("/a2ui/events?session=my-session", {
  sendUrl: "/a2ui/actions?session=my-session",
});
const connection = transport.connect();
```

`sendUrl` defaults to the event URL. Each default SSE `message` event must contain one standard A2UI JSON message in `data`. The server must accept each POST body as one standard renderer-to-agent JSON message, return a successful HTTP status, and publish agent messages to the event stream. POST response bodies are ignored.

Outbound POSTs wait for the SSE connection to open and execute in send order. An SSE or POST failure closes the connection and rejects its message stream. Create a fresh connection and renderer before reconnecting; do not let an automatic SSE reconnect send a snapshot to an old renderer. Outbound messages are not retried because their effects may already have run.

`LocalStreamTransport` provides the contract for deterministic local streams. Its `LocalStreamOptions.handleMessage` callback accepts the complete standard renderer-to-agent union and returns ordered agent messages. Add adapters for HTTP or another application-owned transport without changing message shapes.

### Errors

Fatal transport failures reject `connection.messages` and therefore the `done` promise returned by `connectMessageProcessor`. Handle that rejection in the application. `TransportError` includes the `transport`, the `operation` (`open`, `receive`, `send`, or `runtime`), and the original `cause`.

For the built-in transports, `connection.close()` ends the message stream normally. Every remote WebSocket close rejects, including a clean close, so the application can inspect the `CloseEvent` in `cause` and decide whether to reconnect. SSE failures preserve the event, request error, or non-successful `Response` as the cause. SharedWorker failures close the port before rejecting. Local action and replay failures preserve the thrown value as the cause.

Malformed message logging and dropping is separate from fatal transport error reporting. Sends do not acknowledge application action execution.

### Tree shaking

The package is side-effect-free. Root named imports and these subpath entry points support tree shaking:

- `@sdui/web/connect`
- `@sdui/web/local`
- `@sdui/web/shared-worker`
- `@sdui/web/sse`
- `@sdui/web/websocket`
- `@sdui/web/worker`

Keep future AG-UI, A2A, MCP, or other SDK-dependent adapters in transport-specific entry points with optional peer dependencies. Do not re-export those adapters from the root entry point.

## Message processor connection

`connectMessageProcessor` registers bootstrapped catalog documents with `Catalog.fromJson`, validates outbound renderer messages, connects a transport, and passes inbound messages to the official `MessageProcessor`. Identical documents are registered once, preserving already registered executable Basic, application, and `ApplicationHost` catalogs. A conflicting document for an existing ID rejects the connection. Catalog registration finishes before the first surface is processed. The factory runs before connecting, so surface listeners are ready for the initial snapshot:

```ts
import { MessageProcessor } from "@a2ui/web_core";
import { basicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import { connectMessageProcessor } from "@sdui/web/connect";

const { processor, connection, done } = connectMessageProcessor(
  transport,
  (outboundListener) => {
    const processor = new MessageProcessor([basicCatalog], undefined, {
      unifiedOutbound: true,
      outboundListener,
    });
    // Register renderer-specific surface listeners here.
    return processor;
  },
);
```

Keep `unifiedOutbound: true` when actions must use the transport. The helper does not select catalogs, processor options, a renderer, or surface identity. Renderer adapters consume the surface created by the official processor, including its `surface.id`; they must not require a duplicate configured application surface ID or rewrite the incoming ID. Call the helper with a fresh processor and transport connection after every disconnect. `done` rejects when the transport stream or processor fails.

A generic remote-application factory in `@sdui/a2ui-svelte-application-host` can return this helper's `{ processor, connection, done }` result directly. The remote host closes the connection and disposes the processor on configuration changes or unmount. The factory retains only transport construction and executable catalog registration; it does not add application-specific UI declarations or command implementations.

## SharedWorker application

`@sdui/web/worker` owns initialization, action serialization, ordered broadcasts, late-client snapshots, and port cleanup. Supply the generated WASM module and the explicit surface ID owned by this mount:

```ts
import { startApplicationWorker } from "@sdui/web/worker";
import init, * as application from "./pkg/browser";

startApplicationWorker({ application, initialize: init, surfaceId: "main" });
```

The worker sends `application.catalog_documents()` as one JSON array before each new port's snapshot. These are component and command schema declarations, not executable function implementations. Recursive declarations are deduplicated by Rust. Initial messages and snapshots contain every live embedded surface in parent-before-child order.

The `sdui` Rust crate owns the `wasm_bindgen` lifecycle glue on WASM targets. Declare the application constructor and state type in the WASM crate:

```rust
sdui::export_application!(crate::application, crate::TodoApp);
```

The invoking Rust crate must depend directly on `wasm-bindgen`. The macro exports `initial_messages(surface_id)`, `catalog_documents()`, `snapshot_messages()`, and async `handle_message(input)`. The worker passes its configured `surfaceId` to the one-shot Rust mount before any initial messages or snapshots are generated. The unmounted application contains no surface ID or component IDs. These functions exchange JSON strings containing only standard A2UI messages, including actions, agent-function calls, renderer-function responses, and renderer errors. TypeScript owns worker synchronization; Rust owns application execution and FFI. Neither layer rewrites surface identity in renderer or transport adapters.

The mounted application has fixed generated components and independently registered catalog commands. Commands emit only `updateDataModel` and a correlated `agentFunctionResponse` after those updates, while snapshots reuse those components with current data and do not replay calls. Standard events and stale renderer responses have no high-level state effect. Standard `Event` and `updateComponents` messages still pass through transports and processors for low-level A2UI protocol producers; high-level static applications do not emit component updates or source-keyed Rust event transitions.

## Reconnection

After any unexpected `done` rejection, close the old connection and create a new connection and fresh renderer state. Catch synchronous socket or transport construction failures in the same application retry loop. A WebSocket adapter represents one attempt, so the retry loop must construct a new WebSocket instead of reusing its transport.

The application owns authentication, reconnect policy, backoff, and cancellation; transports do not reconnect. Use capped exponential backoff with jitter to avoid retry storms, and stop the loop when the application intentionally closes. Reset backoff only after a stable connection. Use open or idle timeouts and server heartbeats where needed: browser WebSockets do not expose ping/pong events to application code.

The example worker and WebSocket server send every message in a complete recursive snapshot before new updates. Do not apply `createSurface` to a renderer that still has that surface. Durable transports can replay missed sequence numbers instead. Do not blindly replay outbound actions because their side effects can already have run.

If the application owner stops, snapshot recovery is unavailable until the application restores its state. Persistence remains application-owned.

## Scope

The package provides no renderer, persistence, executor, catalog negotiation beyond runtime bootstrap, authentication, connection recovery, or custom A2UI envelopes. Its only official SDK dependency is `@a2ui/web_core` for protocol types and schema validation.
