# Browser example

The reusable Todo application with configurable Rust application instances and the Svelte 5 Basic renderer.

- `../todo`: the independent Todo Rust crate, Basic Catalog generation, and WASM adapter.
- `rust/`: the WebSocket session server.
- `src/App.svelte`: the application shell and instance list.
- `src/BrowserInstance.svelte`: Basic controls, backend selection, and one session lifecycle.
- `src/mount-a2ui-svelte.ts`: the Svelte Basic mount and processor lifecycle.
- `scripts/serve.ts`: starts the WebSocket server and Vite together.
- `../../packages/web`: renderer-independent processor connections and transports.
- `../../packages/a2ui-svelte-basic/catalog.json`: the only Basic schema input to Rust code generation.

## Ownership

| Owner                | Responsibility                                                                                       |
| -------------------- | ---------------------------------------------------------------------------------------------------- |
| `TodoApp`            | Todo state, typed catalog commands, a state-independent template, and standard function-call actions |
| Mount callers        | Explicit `main` surface identity for each native or WASM application mount                           |
| `@sdui/web`          | Processor connection, outbound validation, transports, and worker synchronization                    |
| Browser example      | Renderer mounting, disposal, session controls, and recovery                                          |
| Svelte Basic package | Basic views, executable official functions, generated catalog, and compiled utilities                |
| Application          | Message processors, catalog registration, transport selection, and persistence                       |

The application definition contains no surface ID or component IDs. `src/application-worker.ts` supplies `surfaceId: "main"` to the WASM worker mount, and `rust/src/server.rs` supplies `"main"` to each native session mount. These mount callers are the only application surface-identity owners. Mount generates stable component IDs; command registration is independent of those IDs. The Svelte adapter consumes the processor-created `surface.id`; renderer and transport adapters never rewrite, namespace, or independently generate application surface identity.

## Instances and transport

The page starts with two instances. **Add instance** creates another independent renderer and connection. Each instance selects:

- **WASM SharedWorker**: Rust executes in the browser.
- **Rust WebSocket**: Rust executes in the native example server.
- **Session ID**: defaults to `browser-example`.

Instances with the same backend and session ID share one application runtime and ordered updates. A different session ID creates independent state. Worker and WebSocket runtimes are separate even when their session IDs match. The default session therefore synchronizes the two initial worker instances immediately.

Backend changes apply immediately. Session ID changes apply on blur when the ID is valid. These changes dispose the old renderer and create a fresh processor. **Remove** closes the connection and disposes the renderer.

The example mounts Svelte Basic directly. Transport, worker names, WebSocket URLs, session routing, and mount configuration are identical for every instance.

## Message flow and recovery

`src/application-worker.ts` supplies the WASM module built from `sdui-todo` and explicit surface ID to `startApplicationWorker`. The worker helper mounts one application per SharedWorker, serializes standard messages and async effects, broadcasts ordered standard messages, and sends `MountedApplication::snapshot()` to late connections without replaying calls.

`rust/src/server.rs` provides the same behavior for native WebSocket sessions. It stores one `MountedApplication` per session ID, serializes the complete standard renderer-to-agent union through a session lock, and broadcasts ordered standard messages. The session ID is in `/ws?session=<id>`; it routes sessions but does not replace the mount-owned surface ID. No custom A2UI fields or envelopes are used.

**Go offline** closes only that instance and preserves its stale UI and processor. Changes made by other instances are missed. **Go online** disposes that old renderer and processor, then creates fresh instances before receiving a full snapshot. Never apply a snapshot to the old processor because it rejects a duplicate `createSurface`. Do not blindly replay outbound actions because effects may already have run.

Server sessions remain in memory until the server stops. SharedWorker state lasts for the worker lifetime. Durable persistence remains application-owned.

`@sdui/web` has no rendering dependency. Its `connectMessageProcessor` helper owns outbound validation and the transport message loop. `src/BrowserInstance.svelte` owns WebSocket creation; `webSocketConnection` adapts one supplied socket. The Svelte mount adapter owns only renderer and processor lifecycles.

## Todo behavior

The static todo template implements add, edit, complete/reopen, delete, filter, and clear completed through `addTodo`, `renameTodo`, `toggleTodo`, `deleteTodo`, `setFilter`, and `clearCompleted` in the application-owned `todo:commands` catalog. Rust argument definitions and view-owned handlers drive the same strict schemas and runtime registration. A direct component-free call and each fallback control execute the same transition; row calls use standard relative item bindings rather than expanded component IDs. Success emits data updates before the correlated empty `agentFunctionResponse`; failure emits only a correlated error and preserves state. The initial `createSurface` contains the complete Todo tree, generated component IDs, the Todo list template, all conditional labels, and all empty states. Data-bound `@accessibility.hidden` expressions control visibility, and standard bindings and functions update values, validation, formatting, and list membership without changing component definitions. No command emits application-driven `updateComponents`. Reconnect snapshots reuse byte-equivalent component definitions with current data and never replay calls.

Empty draft and edit TextFields stay neutral; standard logical and `regex("\\S", path)` checks show errors for whitespace-only input. Add and Save buttons keep strict non-empty checks. Rust validates and trims every submitted title.

## Installation and styles

Install the locked workspace from the repository root:

```sh
pnpm install
```

`src/App.svelte` and `src/BrowserInstance.svelte` use `@sdui/a2ui-svelte-basic/controls` for their own controls as well as the A2UI surfaces. They do not import UI SDK components directly. Instance actions use accessible text labels with `@lucide/svelte` icons. `src/style.css` imports the compiled Basic utilities and their default shadcn neutral theme:

```css
@layer ui-sdk;
@import "@sdui/a2ui-svelte-basic/styles.css";
@import "tailwindcss";
```

The document root uses the `dark` class to select the dark tokens from the same Basic theme. No demo-specific theme variables are needed. Consumers do not need to scan `node_modules` for component classes. See `packages/a2ui-svelte-basic/README.md` for package installation and ownership details.

## Catalog generation and custom catalogs

The Basic package owns canonical Zod 4 authoring definitions. `catalog.json` is generated, checked into Git, and loaded by the Svelte runtime through `Catalog.fromJson()`. The browser root entries do not import Zod 4 or authoring code.

```sh
pnpm --filter @sdui/a2ui-svelte-basic run generate:catalog
pnpm --filter @sdui/a2ui-svelte-basic run check:catalog
pnpm --filter @sdui/todo run check:catalog
```

`../todo/build.rs` resolves only the checked-in Basic file from `CARGO_MANIFEST_DIR`. Cargo never invokes pnpm. Rust definitions in `../todo/src/view.rs` own the application commands, and `pnpm --filter @sdui/todo run check:catalog` checks deterministic Rust regeneration of `../todo/catalog.json`. `src/todo-catalog.ts` loads the same document with the official `Catalog.fromJson()` so the browser processor validates and routes every Todo command. `../todo/BASIC-NOTICE` records the official upstream commit and Apache License 2.0 attribution.

Application-owned catalogs use `@sdui/a2ui-svelte/authoring` in Node-only generation code, `@sdui/a2ui-svelte/catalog-json` to emit JSON, and `@sdui/a2ui-svelte/runtime-catalog` to attach views and functions at runtime. Keep authoring definitions out of browser entry points. See `packages/a2ui-svelte/README.md` for the complete custom-catalog and reconnect examples.

## Run

From the repository root:

```sh
pnpm install
pnpm run dev
```

The browser example owns its WASM build. `pnpm --filter @sdui/browser-example run build:wasm` builds the `sdui-todo` crate into `apps/browser-example/src/pkg/`.

The command builds the required packages and WASM, reserves a dynamic internal WebSocket port, starts the Rust server, and starts the named `sdui-browser` portless route. Vite proxies same-origin `/ws` connections to Rust. Portless supplies the dynamic Vite `PORT` and prints the local `.localhost` URL.

Run only the native WebSocket server with:

```sh
pnpm --filter @sdui/browser-example run server
```

It listens on `127.0.0.1:8081` by default. Set `SERVER_WS_ADDR` to change the socket address.

## Validate

Run the relevant commands sequentially from the repository root:

```sh
cargo test -p sdui-todo -p sdui-browser-example
pnpm --filter @sdui/a2ui-svelte run check
pnpm --filter @sdui/a2ui-svelte-basic run check
pnpm --filter @sdui/a2ui-svelte test
pnpm --filter @sdui/a2ui-svelte-basic test
pnpm --filter @sdui/web test
pnpm --filter @sdui/browser-example test
pnpm run check
pnpm run build
```

For release validation, also run `pnpm pack` for both Svelte packages and inspect their catalogs, declarations, Svelte sources, component subpaths, and styles.

Use `pnpm run preview` and Playwriter for production checks:

- Confirm `dist/assets/` contains application-worker JavaScript and browser WASM assets.
- Confirm the dependencies and output contain no Lit renderer, Zod 4, or catalog authoring code.
- Exercise two surfaces, synchronized and independent actions, and reconnection.
- Exercise todo controls and validation.
- Use role and label selectors for inputs; input values are not page text.
- Stop all preview processes after validation.
