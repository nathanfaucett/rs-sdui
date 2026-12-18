# Browser example

A Rust-declared browser shell for native inline Todo composition and isolated remote Todo applications. The page starts with one inline Todo and two remote instances. TypeScript contains only generic renderer bootstrap, backend-factory registration, styles, and statically analyzable worker entry points.

## Ownership

| Owner                                | Responsibility                                                                                                                        |
| ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------- |
| `rust/src/browser.rs`                | Page content, inline Todo state, remote instance collection, backend/session/connectivity declarations, commands, and observed status |
| `rust/src/server.rs`                 | Native Todo WebSocket sessions, standard messages, catalog bootstrap, and snapshots                                                   |
| `src/main.ts`                        | Generic processor creation, remote backend-factory registration, shell connection, and root `A2uiApplication` mount                   |
| `src/application-worker.ts`          | Todo WASM worker entry point                                                                                                          |
| `src/shell-worker.ts`                | Rust browser-shell WASM worker entry point                                                                                            |
| `@sdui/a2ui-svelte`                  | Base surface/node rendering and runtime helpers                                                                                       |
| `@sdui/a2ui-svelte-application-host` | The custom `ApplicationHost` catalog, local/remote host views, and remote lifecycle                                                   |
| `@sdui/web`                          | Renderer-independent processor connections, transports, and worker synchronization                                                    |

There are no application-specific Svelte components, TypeScript catalog documents, command adapters, local instance arrays, or manual nested renderer owners. `ApplicationHost` is SDUI infrastructure, not an official A2UI component. Every application root remains a canonical A2UI `Surface`.

## Composition

`BrowserApp` owns `inline_todo: TodoApp` and `instances: Vec<BrowserInstance>`. The inline Todo uses `sdui_todo::application().inline(...)`, so its native components, state prefix, and scoped command catalogs join the shell surface without a second command source. The parent field owns the inline initial state and complete atomic transition.

Each remote instance uses `RemoteApplication::new("todo", backend)`. `BrowserApp` and `BrowserInstance` derive `Paths`, so typed state paths supply backend, session, desired `online` state, and status identity. Every remote host creates an independent processor and transport connection. Its remote backend supplies `main` as the canonical surface ID; remote processors do not share surface state with the shell or each other.

Rust commands add and remove instances, select `worker` or `websocket`, and set desired connectivity. The generic host applies application, backend, session, target, or connectivity changes by closing the old connection and disposing its processor before creating a fresh session. A bound session edit is held during focus and applied on focusout. Empty or invalid sessions do not connect.

Observed `connected`, `offline`, or `error` status returns through the declared `setConnectionStatus` agent function call on the shell surface. The host resolves declared instance, backend, session, and online arguments. No private status channel or custom A2UI envelope exists.

## Sessions and recovery

- **WASM SharedWorker**: Todo Rust executes in `application-worker.ts`. Worker names are `a2ui-<session>`.
- **Rust WebSocket**: Todo Rust executes in `rust/src/server.rs`. The session is `/ws?session=<id>`.
- The shell runs in `shell-worker.ts` under the fixed `a2ui-browser-shell` worker name.

Instances with the same backend and session share one Todo runtime and ordered updates. A different session creates independent state. Worker and WebSocket runtimes remain separate even when their session IDs match. The two initial worker instances therefore synchronize through `browser-example`.

Going offline closes only the selected remote connection. Other remote instances continue. Going online or changing backend/session creates a fresh processor and connection before applying a complete backend snapshot. Duplicate-surface recovery is never used. Outbound actions are not replayed because their effects may already have run. Native sessions remain in memory until the server stops; worker state lasts for the worker lifetime.

## Catalogs

Rust view definitions remain the only application command source. The Todo crate generates Basic component helpers from `packages/a2ui-svelte-basic/catalog.json`. The browser crate generates its `Container` helper from `packages/a2ui-svelte-application/catalog.json`. The separate host package generates `packages/a2ui-svelte-application-host/catalog.json` from its Zod 4 authoring definition. Custom catalog IDs are the GitHub Raw URLs for these root package documents.

Each mounted runtime exposes the component catalogs used by generated builders, the `ApplicationHost` catalog, and collected command catalogs. Workers and the WebSocket server send those documents before the first A2UI surface. `connectMessageProcessor` registers schema-only catalogs while preserving executable Basic, application, and `ApplicationHost` catalogs. The client never receives Rust command implementations.

Build the packages and both WASM modules from the repository root:

```sh
pnpm --filter @sdui/browser-example run build:packages
pnpm --filter @sdui/browser-example run build:wasm
```

The Todo build uses `apps/todo`'s default `wasm-export` feature. The shell depends on Todo with that feature disabled, so one final WASM module has one application export set.

## Run

```sh
pnpm install
pnpm run dev
```

`pnpm run preview` performs the same production server setup. `scripts/serve.ts` reserves a WebSocket port, starts the native Todo server, and starts the named `sdui-browser` Vite route. Set `SERVER_WS_ADDR` when running the native server directly; its default is `127.0.0.1:8081`.

## Validate

Run relevant commands sequentially from the repository root:

```sh
cargo test -p sdui-todo -p sdui-browser-example
pnpm --filter @sdui/a2ui-svelte run check
pnpm --filter @sdui/a2ui-svelte-application-host run check
pnpm --filter @sdui/a2ui-svelte-basic run check
pnpm --filter @sdui/a2ui-svelte test
pnpm --filter @sdui/a2ui-svelte-application-host test
pnpm --filter @sdui/a2ui-svelte-basic test
pnpm --filter @sdui/web test
pnpm --filter @sdui/browser-example test
pnpm run check
pnpm run build
```

For production validation, use `pnpm run preview` and Playwriter:

- Confirm `dist/assets/` contains Todo and shell worker JavaScript and both browser WASM assets.
- Confirm the output contains no Lit renderer, Zod 4, or catalog authoring code.
- Verify the Rust-declared heading, inline Todo, two initial remote instances, and add/remove controls.
- Add a Todo inline and in a remote instance. Verify shared-session synchronization and independent-session isolation.
- Change backend, edit a session and apply it on focusout, and exercise offline/online recovery.
- Use role and label selectors for inputs. Input values are not page text.
- Stop all preview processes after validation.
