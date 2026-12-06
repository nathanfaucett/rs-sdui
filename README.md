# sdui

Server-driven UI (SDUI) tools built on the [official A2UI v1.0 specification](https://a2ui.org/specification/v1.0-a2ui/).

Write owned Rust state, explicit transitions, and fluent catalog views. Run the same application on a server, in WASM, or on another Rust target. The output is always standard A2UI JSON. Transport and rendering stay outside the library.

The Rust crates are not a full A2UI Core SDK, Agent SDK, or renderer. Official A2UI SDKs perform renderer-side expression evaluation, local input state, function execution, and rendering. The Svelte packages connect those SDKs to catalog rendering. The workspace provides offline function-schema validation and bidirectional function RPC, but no inference compiler, catalog negotiation, async executor, or native rendering.

## Rust crates

| Crate          | Purpose                                                                                                                                 |
| -------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| `a2ui`         | Standard A2UI v1.0 component, dynamic-value, and message types.                                                                         |
| `a2ui-a2a`     | Optional native A2UI v1.0 bindings for official A2A v1 JSON-RPC clients and servers.                                                    |
| `sdui`         | Owned state machines, typed state bindings, declarative views, and browser lifecycle exports. Enable `function` for validation and RPC. |
| `sdui-codegen` | `build.rs` generation of typed component builders and function helpers from catalog JSON Schema files.                                  |
| `sdui-derive`  | Proc-macro implementations of the `A2uiData`, `Command`, and `CommandValue` derives exported by `sdui`.                                 |

Use `a2ui` alone for wire-level protocol code. `sdui` depends on `a2ui` but does not re-export its types. No third-party Rust A2UI implementation is used.

`sdui` does not include a component catalog. Applications own their component schemas and generate typed builders with `sdui-codegen`. Application commands use Rust definitions instead. The examples below use an application-owned `generated::basic` module.

## TypeScript packages

| Package                              | Purpose                                                                                                            |
| ------------------------------------ | ------------------------------------------------------------------------------------------------------------------ |
| `@sdui/web`                          | Renderer-independent processor connections, async transports, and SharedWorker synchronization.                    |
| `@sdui/a2ui-svelte`                  | Svelte 5 surfaces, Zod 4 catalog authoring, deterministic JSON generation, and runtime JSON loading.               |
| `@sdui/a2ui-svelte-application-host` | SDUI-owned local and remote application composition, the custom `ApplicationHost` catalog, and its Svelte views.   |
| `@sdui/a2ui-svelte-basic`            | The 18 Basic Svelte views, official Basic function implementations, generated `catalog.json`, and compiled styles. |

Reusable TypeScript, WASM, and npm packages live under `packages/`. See the [`@sdui/web` guide](packages/web/README.md) for transport, worker, and reconnection APIs.

## Applications

| Application             | Purpose                                                        |
| ----------------------- | -------------------------------------------------------------- |
| `@sdui/browser-example` | One Rust/WASM todo application with the Svelte Basic renderer. |

Deployable and demo applications live under `apps/`.

## Application quick start

Use owned Rust state, Rust-defined view commands, and reusable static view templates. A template receives a typed view scope, but no current state, surface ID, or component ID. Catalog functions declare authoritative behavior independently of the components that call them. No application trait, message enum, reducer, or action-conversion impl is required.

```rust
use a2ui::{DataBinding, RendererToAgentMessage};
use crate::generated::basic::{self, Button, Column, Text};
use sdui::{A2uiData, Application, CatalogDefinition, Command, Element, ViewScope};
use serde::{Deserialize, Serialize};

#[derive(A2uiData, Clone, Default, Serialize)]
struct Counter {
    value: i64,
}

fn value_label(path: DataBinding) -> impl Into<Element> + 'static {
    Text::new(path)
}

const COMMANDS: CatalogDefinition =
    CatalogDefinition::new("counter:commands", "Counter commands");

/// Increments the counter.
#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct Increment {
    amount: i64,
}

fn counter_view(scope: ViewScope<Counter>) -> Element {
    let increment = Increment::handler(|state: &Counter, args: Increment| Counter {
        value: state.value + args.amount,
    });
    Column::new((
        value_label(scope.paths().value()),
        Button::new(Text::new("Increment"), increment.call(1)),
    ))
    .into()
}

let definition = Application::new(basic::CATALOG_ID, Counter::default(), counter_view);
let catalog_json_values = definition.export_catalogs()?;
let (mut app, initial_messages) = definition.mount("counter")?;
let message: RendererToAgentMessage = serde_json::from_str(&incoming_json)?;
let update_messages = app.handle_message(message).await?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

`Application::new` stores the surface catalog, initial state, and template without deployment identity. The view owns each typed command handler. Mount collects command schemas and behavior during the same walk that flattens components. `export_catalogs()` exposes the same Rust-defined schemas as deterministic standard JSON for non-Rust consumers. Use `.command(handler)` for a headless command with no button. The mount caller supplies the exact surface ID. Mount evaluates the template once, generates deterministic UAX #31-compatible component IDs, discovers bindings, flattens the standard A2UI component list, and serializes the initial data model. The returned `MountedApplication` retains no view function and cannot rebuild its components.

Static components still support dynamic data. Typed bindings, standard expressions and functions, validation, formatting, data-bound visibility, and `Template` list membership change renderer-evaluated values without changing component definitions.

Applications can also be inlined through generated static-field slots. Inline children contribute native components and scoped commands to the parent surface while the parent owns the complete state and atomic transition. Embedded applications instead retain independent state and canonical child surfaces rendered through `ApplicationHost`. The modes compose recursively. See the [`sdui` application guide](crates/sdui/README.md#inline-applications) for inline ownership and [embedded applications](crates/sdui/README.md#embedded-applications) for surface identity, routing, snapshots, catalogs, and lifecycle.

A component-free `callAgentFunction` for `increment` with `functionCallId: "increment-1"` emits the changed state and then its correlated success response:

```json
[
  {
    "version": "1.0",
    "updateDataModel": {
      "surfaceId": "counter",
      "path": "/value",
      "value": 1
    }
  },
  {
    "version": "1.0",
    "agentFunctionResponse": {
      "functionCallId": "increment-1",
      "value": null
    }
  }
]
```

No component update is needed because the existing text binding reads the new value. High-level application commands emit only data-model updates and their standard function responses. Standard `a2ui::UpdateComponents` and `a2ui::Event` support remain available to low-level protocol producers, transports, and renderers; standard events do not execute high-level state transitions.

Serialize each returned `AgentToRendererMessage` in order. Send it through a local call, WebSocket, SSE, HTTP, or another application-owned transport. The Rust application runtime has no transport dependency.

See the [`sdui` application guide](crates/sdui/README.md) for typed paths, commands, effects, the complete JSON tree, emission and rollback rules, catalog functions, and standard event authoring without the runtime.

## Generate helpers for your catalogs

Add `a2ui`, `sdui`, and `serde_json` as dependencies, and `sdui-codegen` as a build dependency. Generated code refers directly to both `a2ui` and `sdui`.

```rust
// build.rs
fn main() -> Result<(), Box<dyn std::error::Error>> {
    sdui_codegen::generate(&[
        sdui_codegen::Catalog::new("basic", "catalogs/basic.json"),
        sdui_codegen::Catalog::new("travel", "catalogs/travel.json"),
    ])
}
```

```rust
// src/generated.rs
include!(concat!(env!("OUT_DIR"), "/a2ui_catalogs.rs"));
```

```rust
// src/lib.rs: exports only
pub mod generated;
pub use generated::*;
```

Each catalog gets its own module, `CATALOG_ID`, `surface()` constructor, typed nested component builders, and a `functions` module for renderer and low-level calls. Required properties are constructor arguments; optional properties are fluent methods. Child properties accept other generated or composed views. The generator supports A2UI v1.0 only. It does not generate application command arguments or registration; define those in Rust with `Command`.

## Official A2A binding

`a2ui-a2a` connects an unmodified `Application<S>` to official A2A v1 JSON-RPC using standard A2UI messages in official A2A `DataPart` arrays. Its default feature set is empty; enable `client`, `server`, or both.

See the [`a2ui-a2a` guide](crates/a2ui-a2a/README.md) for identity, session and task stores, cancellation, recovery, and current limits.

## Browser example

```sh
pnpm install
pnpm run dev
```

The todo example provides selectable WASM SharedWorker and native Rust WebSocket backends, standard A2UI messages, and the Svelte Basic renderer. See the [browser example guide](apps/browser-example/README.md) for sessions, reconnection, local processes, and validation.

## Validation

Install the formatting and lint hooks with `pre-commit install`. Run them against every tracked file with `pre-commit run --all-files`.

See [local validation](AGENTS.md#local-validation) for workspace and production browser checks.
