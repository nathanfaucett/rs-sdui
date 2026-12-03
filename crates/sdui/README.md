# `sdui` application guide

This guide covers the detailed `sdui` application contracts. See the [workspace quick start](../../README.md#application-quick-start) for a complete counter example and catalog generation setup.

## State and view templates

Derive `A2uiData` on state, nested structs, and scalar enums. Structs provide `Type::paths()`; enums act as scalar fields. Generated bindings follow Serde names, and removed Rust fields fail at compile time. Collection fields use `.index(index)`. The derive follows Serde `rename`, `rename_all`, `flatten`, `skip`, and `skip_serializing`. It currently accepts named, non-generic structs and enums. Use typed paths for application state; reserve `DataBinding::new` for relative list-template bindings and wire-level protocol code.

An unmounted `Application` owns initial state, a catalog, and a state-independent view template. The template receives no current state, surface ID, or component ID. State must implement `Serialize` and produce a JSON object. Use `#[serde(skip)]` for clients or other non-data fields.

The mount caller owns surface identity and passes it to `Application::mount(surface_id)`. Mount consumes the definition and evaluates the template once. It generates deterministic, unique, UAX #31-compatible component IDs from unambiguous child keys where available and child indices otherwise, discovers bindings, validates the complete surface, and returns a `MountedApplication` with its initial `createSurface` message. The reserved A2UI `root` component ID is a mount implementation detail, not application-selected surface identity. Later commands and snapshots reuse the fixed components without evaluating the template again. Command registration never depends on these component IDs.

Static component definitions do not make the rendered interface static. Typed bindings and standard expressions and functions support changing text and values, validation, formatting, and visibility. `Template` supports data-bound list membership. These features change renderer-evaluated data, not the mounted component tree.

Component functions can return a concrete generated type, `impl Into<Element>`, or `Element` when composition needs type erasure. Tuples hold heterogeneous children. Arrays and `Vec` hold homogeneous children. `Children` can also collect an iterator of generated or erased views. No component macro is required.

Use `Template` for a data-bound child list. It accepts a typed collection path and one template element. SDUI generates the disconnected template ID, emits the standard `{componentId, path}` child list, and retains template event handlers. Use relative `DataBinding::new` paths inside the template:

```rust
use a2ui::DataBinding;
use sdui::Template;

let todo_list = List::new(Template::new(
    State::paths().todos(),
    Text::new(DataBinding::new("title")),
));
```

## Standard events and command effects

`Event::context` keeps standard A2UI expressions and data bindings in JSON. The official renderer evaluates them before sending the action. `Event` and `ActionMessage` remain low-level protocol types for producers, processors, and transports. A high-level `Application` does not attach Rust transitions to source component IDs. Its `handle_message` boundary accepts standard event envelopes without changing state or emitting messages.

Use generated `*Function::register` for pure commands and `*Function::register_effect` for asynchronous effects. An effect returns `Effect<S>`, which owns a future that returns the next state. The workspace does not provide an HTTP client or a `Client` type; those belong to the application. Capture an application-owned client or its `Arc` in the command effect callback.

The callback and future are Rust-only. A2UI JSON contains the standard function call, not the I/O operation. `handle_message()` awaits the selected command, validates and serializes the next state, then commits it without evaluating the template or changing components. Native effects are `Send`; WASM effects are local. `handle_message()` does not spawn work or select an executor. Choose Tokio, another executor, a local WASM task, or direct `.await` in the application.

## Complete JSON tree

Serialize the messages returned by `mount()` to inspect the entire UI:

```rust
let complete_a2ui_json = serde_json::to_string_pretty(&initial_messages)?;
```

A2UI represents the tree as a flat component list with generated ID references. For the [counter example](../../README.md#application-quick-start), the initial message is:

```json
[
  {
    "version": "1.0",
    "createSurface": {
      "surfaceId": "counter",
      "catalogId": "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json",
      "components": [
        {
          "id": "root",
          "component": "Column",
          "children": ["root_i0", "root_i1"]
        },
        {
          "id": "root_i0",
          "component": "Text",
          "text": { "@path": "/value" }
        },
        {
          "id": "root_i1",
          "component": "Button",
          "child": "root_i1_k5_child",
          "action": {
            "functionCall": {
              "@call": "increment",
              "catalogId": "counter:commands",
              "args": { "amount": 1 }
            }
          }
        },
        { "id": "root_i1_k5_child", "component": "Text", "text": "Increment" }
      ],
      "dataModel": { "value": 0 }
    }
  }
]
```

The complete visual tree and state are JSON. Registered Rust transitions and I/O callbacks are application behavior and intentionally have no A2UI JSON representation. Catalog declarations describe their callable names and arguments. The exact multi-component wire shape is also asserted in `crates/sdui/tests/static_mount.rs`.

## Emission and state rules

- `Application::mount(surface_id)` validates the complete template and emits one `createSurface` with the exact caller-supplied surface ID. Serialize the returned messages directly to a file, stream, or transport.
- `snapshot()` clones fixed components and current data into one complete `createSurface` for a newly connected renderer. It does not evaluate the template, replay commands, or change lifecycle state.
- `handle_message()` executes a registered catalog command independently of source components. Validation, transition, effect, and state-serialization failures roll back Rust state without changing components or command registration. External side effects cannot roll back.
- Changed state emits only path-scoped `updateDataModel` messages. Arrays and scalar values update at their exact paths. A successful command emits its correlated empty `agentFunctionResponse` after those updates.
- Removing an object key replaces the smallest parent object because A2UI has no key-deletion message. Other changes do not send the root model.
- Bound paths are refreshed after each completed command. A2UI inputs can change renderer-local data without notifying Rust, so these small updates restore application-owned values.
- Unchanged, unbound state emits no data-model messages; its command still returns a success response.
- Application commands never emit `updateComponents`, including list-membership and visibility changes. Snapshots retain byte-equivalent component definitions.
- `handle_message()` accepts the complete standard renderer-to-agent union. Wrong-surface or unknown commands return correlated standard errors. Standard events, stale renderer-function responses, and renderer errors return no messages and do not change application state.
- `close()` consumes the mounted runtime and emits `deleteSurface` for the mount-selected ID. Mount a fresh `Application` to materialize another surface.

The unmounted `Application` owns no surface ID. Each `MountedApplication` owns the surface ID supplied by its mount caller, one surface catalog, and optional command catalogs. Use separate mounted instances with unique surface IDs for multiple surfaces. Renderers and transport adapters consume that identity from standard messages; they do not rewrite or independently generate it. Capture clients and other external resources in command/effect callbacks instead of storing them in cloned UI state.

Use `sdui::function::RendererMessageProcessor` when an agent also needs general function RPC and pending renderer-call correlation. The application runtime does not evaluate expressions.

The low-level `a2ui` crate and standard processors and transports retain full `Event`, action, and `UpdateComponents` support for protocol code. Those wire capabilities are distinct from high-level static application authoring: `MountedApplication` never emits component updates after mount and has no source-component-keyed transition registry.

## Catalog functions

Generated function builders have typed required arguments, typed fluent optional arguments, and conversions based on `returnType`, `allowedCallers`, and `requiresUserActivation`:

```rust
use a2ui::CheckRule;
use crate::generated::basic::{self, Button, Text};

let price = Text::new(
    basic::functions::format_currency("USD", Booking::paths().price())
        .decimals(2)
        .grouping(true),
);
let required = CheckRule::new(basic::functions::required(Booking::paths().price()));
let help = Button::new(
    Text::new("Documentation"),
    basic::functions::open_url("https://a2ui.org/"),
);
```

Use renderer functions for formatting, checks, and local actions. Use the catalog commands below for authoritative behavior independent of elements. Other agent functions remain available for discrete backend operations without an LLM turn.

The optional `sdui::function` module validates complete function calls offline against the official common schema and each catalog. `AgentFunctions::register` deserializes resolved arguments into a Rust type and validates the return JSON. `RendererFunctionCalls` correlates `functionCallId`, validates results, and supports optional timeouts, explicit cancellation, surface cancellation, and disposal. No executor or transport is selected.

```rust,ignore
let catalogs = sdui::function::CatalogSet::from_json(catalog_json)?;
let mut processor = sdui::function::RendererMessageProcessor::new(catalogs);
processor.agent_functions_mut().register(
    catalog_id,
    "checkInventory",
    |args: InventoryArgs, context| async move {
        check_inventory(args, context).await
    },
)?;

match processor.process(renderer_message).await {
    sdui::function::Dispatch::Handled(messages) => send(messages),
    sdui::function::Dispatch::Unhandled(message) => {
        send(app.handle_message(message).await?);
    }
}
```

Complex catalog schema shapes without a small safe Rust mapping accept `serde_json::Value`; the generator does not invent replacement semantics. Generated conversions respect the declared return type, caller permissions, and user-activation requirements. Raw `FunctionCall` remains the low-level escape hatch. Multiple catalogs can be used on one surface with the standard `@catalogId` and `catalogId` fields.

### Rust-defined view commands

Define application commands in Rust with `Command`. A shared `CatalogDefinition` owns the catalog ID and title. Argument structs follow Serde names and support strings, numbers, booleans, optional fields, empty arguments, and scalar enums derived with `CommandValue`. Rust documentation supplies command and argument descriptions.

Create one reusable handler beside the view and use its typed `.call(...)` builder for each action. Required fields are call parameters; `Option` fields are fluent setters. String, number, and Boolean parameters accept the corresponding A2UI dynamic values. Use `effect_handler` for an asynchronous `Effect<S>`. Handler clones share registration identity; different handlers for the same catalog function fail collection.

```rust,ignore
const COMMANDS: CatalogDefinition =
    CatalogDefinition::new("counter:commands", "Counter commands");

/// Increments the counter.
#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct Increment {
    amount: i64,
}

fn view() -> Element {
    let increment = Increment::handler(|state: &Counter, args: Increment| Counter {
        count: state.count + args.amount,
    });
    Button::new(Text::new("Increment"), increment.call(1)).into()
}

let application = Application::new(COMMANDS.id(), Counter::default(), view);
let catalog_json_values = application.export_catalogs()?;
let (mounted, initial_messages) = application.mount("counter")?;
```

The existing view walk collects handlers from actions, nested children, and disconnected list templates. Mount installs the collected registry. Direct `callAgentFunction` messages and rendered calls therefore share behavior without central registration. Use `.command(handler)` on any element to declare a headless command with no button action. Neither operation serializes Rust callbacks.

`export_catalogs()` uses the same collector without mounting a surface. It returns deterministically ordered standard schema-only A2UI v1.0 catalog JSON values. Serialize these values as generated interoperability artifacts; Rust remains the source of truth.

### Imported application commands (legacy)

An application-owned catalog function with `returnType: "void"` and `allowedCallers: "rendererOrAgent"` declares an authoritative application command. The generator emits its ordinary view function builder, a `*Args` Rust type from the same argument schema, and typed `*Function::register` and `*Function::register_effect` methods. Application code does not duplicate the argument struct or attach the command to a component ID.

Enable the `function` feature, supply the catalogs before registration, and register behavior independently of the fallback view:

```rust,ignore
let catalogs = sdui::function::CatalogSet::from_json(include_str!("catalog.json"))?;
let mut application = Application::new(counter::CATALOG_ID, Counter::default(), view)
    .with_catalogs(catalogs);
counter::functions::IncrementFunction::register(
    &mut application,
    |state: &Counter, args: counter::functions::IncrementArgs| Counter {
        count: state.count + args.amount,
    },
)?;
let (mut application, initial_messages) = application.mount("counter")?;
```

A fallback button uses `counter::functions::increment(1)` as its standard function-call action. The renderer sends that action as a standard `callAgentFunction`; a native caller can send the same message without a source component. Pass the complete standard renderer-to-agent union to `MountedApplication::handle_message`. Standard event envelopes remain valid but execute no high-level transition; low-level producers can process them separately without a parallel application command API.

Calls are validated against the selected catalog and deserialized into the generated argument type before the transition runs. A successful command commits the next state, emits path-scoped `updateDataModel` messages, and then emits its correlated `agentFunctionResponse` with `value: null`. `state()` and `snapshot()` expose the committed state. Validation, transition, effect, and next-state serialization failures emit no updates, preserve the previous state, and return a correlated standard function error.

`handle_message` borrows the mounted application mutably for the complete call, so direct callers serialize command execution within that session. Session transports must preserve their existing per-session queues. Commands are not retried. State commits are atomic, but completed external effects cannot be rolled back when a later step fails. These rules add no message fields, retries, custom envelopes, or renderer requirements.

## Author a surface without the runtime

```rust
use a2ui::Event;
use crate::generated::basic::{self, Button, Column, Text};
use sdui::{A2uiData, SurfaceExt};
use serde::Serialize;

#[derive(A2uiData, Serialize)]
struct Form {
    name: String,
}

#[derive(A2uiData, Serialize)]
struct State {
    form: Form,
}

let message = basic::surface("main").root(Column::new((
    Text::new("A2UI from Rust"),
    Button::new(
        Text::new("Submit"),
        Event::new("submit").context("name", State::paths().form().name()),
    ),
)));

let standard_a2ui_json = serde_json::to_value(message.into_message())?;
```

The result is a standard `createSurface` message with `version: "1.0"`. This low-level API can also construct standard `UpdateComponents` messages for protocol producers. It is separate from the high-level static `Application` template lifecycle.
