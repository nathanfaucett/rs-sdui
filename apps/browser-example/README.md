# Browser example

One todo application with configurable Rust application instances, the Svelte 5 Basic renderer, and a complete Basic Catalog gallery.

- `rust/`: the declarative application, native JSON stream, WebSocket session server, and WASM adapter.
- `src/App.svelte`: the application shell and instance list.
- `src/BrowserInstance.svelte`: Basic controls, backend selection, and one session lifecycle.
- `src/mount-a2ui-svelte.ts`: the Svelte Basic mount and processor lifecycle.
- `scripts/serve.ts`: starts the WebSocket server and Vite together.
- `../../packages/web`: renderer-independent processor connections and transports.
- `../../packages/a2ui-svelte-basic/catalog.json`: the only Basic schema input to Rust code generation.

## Ownership

| Owner                | Responsibility                                                                        |
| -------------------- | ------------------------------------------------------------------------------------- |
| `TodoApp`            | Todo and Gallery state, pure actions, views, and standard A2UI messages               |
| `@sdui/web`          | Processor connection, outbound validation, transports, and worker synchronization     |
| Browser example      | Surface mounting, disposal, session controls, and recovery                            |
| Svelte Basic package | Basic views, executable official functions, generated catalog, and compiled utilities |
| Application          | Message processors, catalog registration, transport selection, and persistence        |

## Instances and transport

The page starts with two instances. **Add instance** creates another independent renderer and connection. Each instance selects:

- **WASM SharedWorker**: Rust executes in the browser.
- **Rust WebSocket**: Rust executes in the native example server.
- **Session ID**: defaults to `browser-example`.

Instances with the same backend and session ID share one application runtime and ordered updates. A different session ID creates independent state. Worker and WebSocket runtimes are separate even when their session IDs match. The default session therefore synchronizes the two initial worker instances immediately.

Backend changes apply immediately. Session ID changes apply on blur when the ID is valid. These changes dispose the old renderer and create a fresh processor. **Remove** closes the connection and disposes the renderer.

The example mounts Svelte Basic directly. Transport, worker names, WebSocket URLs, session routing, and Rust startup are identical for every instance.

## Message flow and recovery

`src/application-worker.ts` supplies the generated WASM module to `startApplicationWorker`. The worker helper initializes one application per SharedWorker, serializes actions and async effects, broadcasts standard messages, and sends `Application::snapshot()` to late connections.

`rust/src/server.rs` provides the same behavior for native WebSocket sessions. It stores one started `Application` per session ID, serializes actions through a session lock, and broadcasts ordered standard messages. The session ID is in `/ws?session=<id>`; no custom A2UI fields or envelopes are used.

**Go offline** closes only that instance and preserves its stale UI and processor. Changes made by other instances are missed. **Go online** disposes that old renderer and processor, then creates fresh instances before receiving a full snapshot. Never apply a snapshot to the old processor because it rejects a duplicate `createSurface`. Do not blindly replay outbound actions because effects may already have run.

Server sessions remain in memory until the server stops. SharedWorker state lasts for the worker lifetime. Durable persistence remains application-owned.

`@sdui/web` has no rendering dependency. Its `connectMessageProcessor` helper owns outbound validation and the transport message loop. `src/BrowserInstance.svelte` owns WebSocket creation; `webSocketConnection` adapts one supplied socket. The Svelte mount adapter owns only renderer and processor lifecycles.

## Todo and gallery behavior

The todo view implements add, edit, complete/reopen, delete, filter, and clear completed. The initial `createSurface` contains the complete Todo and Gallery trees, the Todo list template, all conditional labels, and all empty states. Data-bound `@accessibility.hidden` expressions control conditional rendering. Actions emit only `updateDataModel`; they never replace component definitions.

Empty draft and edit TextFields stay neutral; standard logical and `regex("\\S", path)` checks show errors for whitespace-only input. Add and Save buttons keep strict non-empty checks. Rust validates and trims every submitted title.

**Open Basic gallery** runs a standard event on the same `TodoApp`. It does not start a second application. The gallery contains all 18 Basic components, all 14 Basic functions, typed bindings, `@checks`, event actions, and an `openUrl` function-call action. It includes static List children, Tabs, a Modal, filterable choices, and date/time, number, text, and boolean inputs. **Reset gallery**, **Open gallery notes**, and **Return to Todo** use ordinary application actions.

Input setters change renderer-local data only. The video and audio controls use non-playing `example.com` fixture URLs; validation must inspect their controls rather than depend on external media playback. The image and poster use the local `gallery.svg` asset.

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
```

`rust/build.rs` resolves that checked-in file from `CARGO_MANIFEST_DIR`. Cargo never invokes pnpm. `rust/BASIC-NOTICE` records the official upstream commit and Apache License 2.0 attribution.

Application-owned catalogs use `@sdui/a2ui-svelte/authoring` in Node-only generation code, `@sdui/a2ui-svelte/catalog-json` to emit JSON, and `@sdui/a2ui-svelte/runtime-catalog` to attach views and functions at runtime. Keep authoring definitions out of browser entry points. See `packages/a2ui-svelte/README.md` for the complete custom-catalog and reconnect examples.

## Run

From the repository root:

```sh
pnpm install
pnpm run dev
```

The command builds the required packages and WASM, reserves a dynamic internal WebSocket port, starts the Rust server, and starts the named `sdui-browser` portless route. Vite proxies same-origin `/ws` connections to Rust. Portless supplies the dynamic Vite `PORT` and prints the local `.localhost` URL.

Run only the native WebSocket server with:

```sh
pnpm --filter @sdui/browser-example run server
```

It listens on `127.0.0.1:8081` by default. Set `SERVER_WS_ADDR` to change the socket address.

Run the native JSON state-loop example with:

```sh
cargo run -p sdui-browser-example
```

## Validate

Run the relevant commands sequentially from the repository root:

```sh
cargo test -p sdui-browser-example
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
- Exercise two surfaces and synchronized and independent actions.
- Exercise every gallery control, checks, Tabs and Modal keyboard flows, and reconnection.
- Use role and label selectors for inputs; input values are not page text.
- Stop all preview processes after validation.
