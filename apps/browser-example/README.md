# Browser example

One todo application with configurable Rust application instances, selectable Svelte 5 and official Lit renderers, and a complete Basic Catalog gallery.

- `rust/`: the declarative application, native JSON stream, WebSocket session server, and WASM adapter.
- `src/mount-a2ui-svelte.ts`: the Svelte Basic mount and processor lifecycle.
- `src/mount-a2ui.ts`: the official Lit mount and processor lifecycle.
- `src/mount-renderer.ts`: side-effect-free, dynamic renderer loading.
- `scripts/serve.ts`: starts the WebSocket server and Vite together.
- `../../packages/web`: renderer-independent processor connections and transports.
- `../../packages/a2ui-svelte-basic/catalog.json`: the only Basic schema input to Rust code generation.

## Ownership

| Owner | Responsibility |
| --- | --- |
| `TodoApp` | Todo state, optional gallery state, pure actions, views, and standard A2UI messages |
| `@sdui/web` | Processor connection, outbound validation, transports, and worker synchronization |
| Browser example | Renderer selection, surface mounting, disposal, session controls, and recovery |
| Svelte Basic package | Basic views, executable official functions, generated catalog, and compiled utilities |
| Application | Message processors, catalog registration, transport selection, and persistence |

## Instances and renderers

The page starts with two instances. **Add instance** creates another independent renderer and connection. Each instance selects:

- **Renderer**: Svelte Basic or official Lit Basic. Svelte is the default.
- **WASM SharedWorker**: Rust executes in the browser.
- **Rust WebSocket**: Rust executes in the native example server.
- **Session ID**: defaults to `browser-example`.

Instances with the same backend and session ID share one application runtime and ordered updates. A different session ID creates independent state. Worker and WebSocket runtimes are separate even when their session IDs match. The default session therefore synchronizes the two initial worker instances immediately.

Renderer and backend changes apply immediately. Session ID changes apply on blur when the ID is valid. These changes dispose the old renderer and create a fresh processor. **Remove** closes the connection and disposes the renderer.

The dynamic renderer loader has no DOM or transport side effects. The Svelte path does not load official Lit Basic views. Transport, worker names, WebSocket URLs, session routing, and Rust startup are identical for both renderers.

## Message flow and recovery

`src/application-worker.ts` supplies the generated WASM module to `startApplicationWorker`. The worker helper initializes one application per SharedWorker, serializes actions and async effects, broadcasts standard messages, and sends `Application::snapshot()` to late connections.

`rust/src/server.rs` provides the same behavior for native WebSocket sessions. It stores one started `Application` per session ID, serializes actions through a session lock, and broadcasts ordered standard messages. The session ID is in `/ws?session=<id>`; no custom A2UI fields or envelopes are used.

**Go offline** closes only that instance and preserves its stale UI and processor. Changes made by other instances are missed. **Go online** disposes that old renderer and processor, then creates fresh instances before receiving a full snapshot. Never apply a snapshot to the old processor because it rejects a duplicate `createSurface`. Do not blindly replay outbound actions because effects may already have run.

Server sessions remain in memory until the server stops. SharedWorker state lasts for the worker lifetime. Durable persistence remains application-owned.

`@sdui/web` has no rendering dependency. Its `connectMessageProcessor` helper owns outbound validation and the transport message loop. `src/main.ts` owns WebSocket creation; `webSocketConnection` adapts one supplied socket. The two mount adapters own only renderer and processor lifecycles.

## Todo and gallery behavior

The todo view implements add, edit, complete/reopen, delete, filter, and clear completed. The subtitle uses `formatString`; the documentation button uses `openUrl`. Empty draft and edit TextFields stay neutral; standard logical and `regex("\\S", path)` checks show errors for whitespace-only input. Add and Save buttons keep strict non-empty checks. Rust validates and trims every submitted title.

**Open Basic gallery** runs a standard event on the same `TodoApp`. It does not start a second application. The gallery contains all 18 Basic components, all 14 Basic functions, typed bindings, `@checks`, event actions, and an `openUrl` function-call action. It includes static List children, Tabs, a Modal, filterable choices, and date/time, number, text, and boolean inputs. **Reset gallery**, **Open gallery notes**, and **Return to Todo** use ordinary application actions.

Input setters change renderer-local data only. The video and audio controls use non-playing `example.com` fixture URLs; validation must inspect their controls rather than depend on external media playback. The image and poster use the local `gallery.svg` asset.

## Installation and styles

Install the locked workspace from the repository root:

```sh
pnpm install
```

`src/style.css` declares the UI SDK cascade layer before Tailwind, imports the compiled Basic utilities, and supplies the shadcn theme variables:

```css
@layer ui-sdk;
@import "@sdui/a2ui-svelte-basic/styles.css";
@import "tailwindcss";

:root {
  --card: var(--color-slate-900);
  --card-foreground: var(--color-slate-100);
  --border: var(--color-slate-700);
  --muted-foreground: var(--color-slate-400);
  --radius: var(--radius-xl);
}
```

Consumers do not need to scan `node_modules` for component classes. See `packages/a2ui-svelte-basic/README.md` for package installation and ownership details.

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
- Confirm the Svelte output excludes Zod 4, authoring code, and official Lit Basic views.
- Exercise two surfaces, synchronized and independent actions, and Svelte/Lit selection.
- Exercise every gallery control, checks, Tabs and Modal keyboard flows, and reconnection.
- Use role and label selectors for inputs; input values are not page text.
- Stop all preview processes after validation.
