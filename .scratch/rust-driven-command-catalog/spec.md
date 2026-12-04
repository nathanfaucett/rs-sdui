# Spec: Rust-driven application command catalogs

Date: 2026-12-03
Status: ready-for-agent

## Problem Statement

An application developer currently maintains one application command in several places. TypeScript catalog authoring defines the command and its arguments. Catalog generation produces checked-in JSON. Rust catalog generation produces call builders and argument types. The view uses the generated call builder, while a separate application module registers the Rust handler.

This direction makes the generated catalog the source of the Rust interface. It separates a command's view usage, arguments, and behavior. A command change can require coordinated TypeScript, JSON, generated Rust, view, and registration edits. Repeated view calls also make naive inline handler registration ambiguous because dispatch remains keyed by catalog function rather than source component.

## Solution

Make Rust command definitions and their view-owned handlers the only source of application-owned command catalogs.

A developer declares command arguments and metadata in Rust, creates a reusable typed command handler in the view, and uses that handler to construct typed function-call actions. The existing view walk collects the command schemas and handlers while it flattens components. Mount builds the runtime catalog and command registry from those collected definitions. A second public operation exports the same collected definitions as deterministic standard catalog JSON without mounting a surface.

The Todo application uses one Rust implementation for native execution, WASM execution, runtime call validation, and JSON catalog generation. TypeScript consumes the generated JSON artifact but no longer defines the commands. Existing A2UI messages, rendered actions, state transitions, error responses, and browser behavior remain unchanged.

The official Basic Catalog remains JSON-driven for components and renderer functions. This change applies to application-owned authoritative commands, not every catalog function.

## User Stories

1. As an application developer, I want to declare a command and its arguments in Rust, so that Rust is the source of truth for its complete contract.
2. As an application developer, I want to define command behavior beside the view that exposes it, so that I do not maintain a separate registration list.
3. As an application developer, I want typed call builders derived from Rust argument definitions, so that invalid view arguments fail during compilation.
4. As an application developer, I want to pass literals, data bindings, and supported function calls to command arguments, so that Rust-defined commands retain standard A2UI dynamic inputs.
5. As an application developer, I want resolved scalar values in handlers, so that command behavior operates on ordinary Rust types rather than renderer expressions.
6. As an application developer, I want Rust structs, scalar enums, Serde names, optional fields, and documentation to drive catalog schemas, so that I do not duplicate schema metadata.
7. As an application developer, I want empty argument structs to produce no-argument calls, so that simple commands remain concise.
8. As an application developer, I want one reusable command handler for several buttons, so that repeated actions do not cause duplicate registrations.
9. As an application developer, I want conflicting handlers for one catalog function rejected during collection, so that dispatch never depends on view order.
10. As an application developer, I want pure transitions and asynchronous effects to use the same declaration model, so that I do not learn parallel catalog APIs.
11. As an application developer, I want commands in nested children and list templates discovered automatically, so that composition does not require manual registration.
12. As an application developer, I want to declare a command without attaching it to a button, so that component-free callers can use headless commands.
13. As an application developer, I want direct standard function calls and view-originated calls to share the same handler, so that native and renderer callers retain identical behavior.
14. As an application developer, I want malformed calls and transition failures to retain their current correlated errors and rollback behavior, so that the authoring refactor does not change runtime safety.
15. As an application developer, I want an unmounted application to export its collected catalog as JSON, so that external consumers can inspect the exact Rust-defined contract.
16. As a maintainer, I want deterministic catalog output and a staleness check, so that generated artifacts are reproducible and reviewed.
17. As a browser maintainer, I want TypeScript to consume the Rust-generated catalog artifact, so that the browser and Rust runtime use identical command declarations.
18. As a maintainer, I want obsolete TypeScript command stubs and generated Rust registration APIs removed, so that no parallel source can drift.
19. As a catalog maintainer, I want the official Basic Catalog generation path preserved, so that application-owned command authoring does not replace standard component generation.
20. As a WASM application developer, I want the same Rust definitions to drive native and browser execution, so that both targets retain one behavior and schema contract.
21. As a renderer user, I want the emitted A2UI JSON and command outcomes to remain compatible, so that this authoring change requires no renderer protocol change.
22. As a reviewer, I want the generated catalog to contain only commands exposed or explicitly declared by the view, so that unused Rust definitions are not advertised accidentally.

## Implementation Decisions

### 1. Source of truth and scope

- Rust owns application command names, argument types, descriptions, catalog membership, handlers, and typed view-call construction.
- A shared Rust catalog definition owns the catalog ID and title. Command definitions reference that catalog instead of repeating its metadata.
- Application commands always declare `returnType: "void"` and `allowedCallers: "rendererOrAgent"`. Pure transitions and effects share these declarations.
- The official Basic Catalog and other external catalogs remain valid inputs for generated components, renderer functions, and low-level function processing.
- Low-level `Catalog`, `CatalogSet`, agent-function, and renderer-function modules remain available. The high-level `Application` no longer needs an imported catalog to execute its own view-defined commands.

### 2. Rust command definitions

- Add a command-definition derive for named, non-generic argument structs. Add corresponding support for scalar string enums used as argument values.
- A command definition supplies its wire name and description. Explicit metadata can override the default lower-camel-case type name; Rust documentation supplies the default description.
- Derive behavior follows Serde field names, renaming rules, optional fields, unknown-field policy, and enum names. The generated argument object is strict by default.
- Required fields become typed call-builder parameters. Optional fields become fluent call-builder setters. Empty structs produce a no-argument call builder.
- Resolved Rust strings, numbers, and booleans produce `DynamicString`, `DynamicNumber`, and `DynamicBoolean` call inputs and catalog schemas. Handler deserialization still produces the concrete Rust values.
- Numeric Rust types retain their deserialization range and integrality checks. For example, an unsigned integer ID needs no application-specific floating-point conversion helper.
- Scalar enums remain literal string enums in the catalog and typed enum values in calls and handlers.
- Unsupported generic, tuple, nested dynamic-object, or arbitrary JSON Schema shapes fail with a focused compile-time diagnostic. This increment does not claim to replace general-purpose JSON Schema authoring.
- The derive generates the command argument deserialization support, schema metadata, and typed call builder. Applications do not manually implement registries, schema objects, or function-call serialization.

### 3. View-owned handlers and actions

- A Rust command definition creates a reusable typed pure handler or effect handler from a closure.
- The typed handler creates calls with the correct catalog ID, function name, argument names, and dynamic argument types.
- Handler clones share one stable registration identity. Use one handler value for repeated actions such as Complete/Reopen and the filter variants.
- A new high-level SDUI action retains both the standard wire action and optional Rust command registration data. Component action inputs use this high-level action so registration data is not discarded during conversion to JSON.
- Low-level A2UI actions remain supported as actions without Rust registrations.
- Elements remain non-generic. Registration data is type-erased while stored in the view and checked against the application state type during collection.
- An element can explicitly declare a handler without using it as that element's action. This preserves commands intended only for component-free calls.
- Handlers and captured resources are Rust-only. They never appear in component JSON, snapshots, data models, or catalog JSON.

### 4. View collection

- Extend the existing view-flattening walk to collect command declarations alongside components and component references.
- Collection covers direct children, child lists, child references, and disconnected list-template elements. Visibility conditions do not remove declarations from the static template.
- Collection does not scan serialized JSON to recover behavior. Typed registration data travels through the high-level action and explicit element declarations.
- Clones with the same registration identity are deduplicated.
- The same catalog ID and function name supplied by different registration identities is an error, even when their schemas or closure bodies appear equivalent. Never choose the first or last handler and never infer closure equality.
- Incompatible catalog metadata, state-type mismatches, invalid definitions, and conflicting registrations fail collection with an actionable command identity.
- An application with no collected commands retains the existing unknown-function behavior for incoming application command calls.

### 5. Mount and execution

- Mount performs one view evaluation and one collection pass. It installs the collected command registry before returning the mounted application.
- Collection failure returns a mount error and no initial surface messages.
- `MountedApplication` continues to execute commands by resolved catalog ID and function name. It does not route by source component ID.
- Direct `callAgentFunction` messages and view-originated calls use the same collected handler and current state.
- Existing argument validation, typed deserialization, pure transitions, effects, state serialization, atomic state commit, rollback, bound-path refreshes, data-model updates, and correlated response ordering remain unchanged.
- Snapshots and command execution do not re-evaluate the view or rebuild the catalog. Mounted components remain fixed.
- Native `Send` behavior and local WASM effect behavior remain target-specific as they are today.
- Remove high-level application catalog injection and JSON-generated command registration methods. Do not retain compatibility shims for the superseded registration workflow.

### 6. Catalog export and runtime delivery

- Expose a public catalog-export operation for an unmounted application. It evaluates and collects the view without requiring a surface ID or returning runtime messages.
- Export uses the same collector and command definitions as mount. No second catalog assembly implementation is permitted.
- Export produces a standard schema-only A2UI v1.0 catalog with an empty component map, complete function declarations, dynamic common-type references, and the standard `anyFunction` union.
- Output order is deterministic. Sort catalogs and functions by stable identifiers rather than hash-map or traversal order.
- A mounted application exposes the collected standard documents through `catalog_documents()`.
- Worker and server hosts send those documents during connection bootstrap before the first A2UI message.
- The generic browser connector registers schema-only catalogs with `Catalog.fromJson()` before processing the first surface. Server function implementations never leave their backend.
- Todo keeps no checked-in command JSON, application-specific TypeScript catalog adapter, or catalog-generation binary.
- Remove the Todo TypeScript command catalog, placeholder execution stubs, TypeScript-to-JSON command generation, and the Todo command catalog's Rust code-generation input.
- Keep Basic Catalog attribution and generation unchanged. Remove dependencies and scripts left unused by the migration.

### 7. Documentation and migration

- Migrate all high-level application command examples and tests to Rust-defined view commands.
- Remove the Todo central registration function and catalog-loading boilerplate. Its application constructor only selects initial state and the view.
- Update the application guide, workspace quick start, and relevant package documentation to describe Rust as the command-catalog source and JSON as a generated interoperability artifact.
- Replace the old APIs directly before release. Do not keep parallel registration or TypeScript command-definition paths.

## Testing Decisions

### Primary seam

Use the existing public application authoring, catalog-export, mount, snapshot, and `MountedApplication::handle_message` interfaces as the primary test seam. Tests assert externally visible catalog JSON, component JSON, state changes, emitted messages, correlated errors, and rollback. They do not inspect erased callbacks, flattened storage, registration identities, or private registry maps.

Use compile-time derive tests only for behavior unavailable at runtime: unsupported definitions, incorrect call argument types, missing required arguments, and invalid command metadata. All runtime behavior uses the primary application seam.

### Test coverage

- A Rust-defined command exports the expected standard catalog declaration and emits the same view function-call JSON as the superseded generated builder.
- The complete Todo runtime catalog preserves every command name, argument schema, enum value, description, catalog ID, and dynamic input reference.
- Every Todo command succeeds through its view-originated call and produces the existing state and data-model outcomes.
- Direct component-free calls share collected handlers with view calls, including a headless command with no action in the view.
- Required, optional, empty, renamed, numeric, Boolean, and scalar-enum arguments validate and deserialize through the public runtime.
- Invalid numeric ranges, fractional unsigned IDs, missing arguments, unknown arguments, and unknown functions retain correlated standard errors without state changes.
- Commands nested in ordinary composition and list templates are collected and executable.
- Handler clones used by several actions register once and all actions dispatch correctly.
- Different registrations for one function fail mount and export without initial messages or partial output.
- A handler declared for a different application state type fails collection with a useful error.
- Pure transitions and effects cover success, handler failure, effect failure, argument failure, next-state serialization failure, and rollback.
- Mount evaluates the view once. Commands, failures, and snapshots do not cause additional evaluations or component changes.
- Exported bytes are deterministic across repeated collection, and bootstrap registers catalogs before the first surface.
- Runtime Todo catalog documents pass the existing Rust catalog parser and the browser's standard catalog loader.
- Existing native transport and browser integration tests demonstrate unchanged action envelopes, synchronization, validation failures, and recovery behavior.

### Prior art and validation

- Extend the existing high-level application command, static-mount, Todo integration, and catalog-validation tests rather than adding registry-specific test modules.
- Use the existing generated-catalog staleness pattern for the Rust exporter.
- Retain the existing native and browser command-loop tests as compatibility evidence.
- Run the workspace Rust and TypeScript validation required for shared cross-language changes. Validate the production browser build because the catalog artifact and generated bundles change.

## Out of Scope

- Replacing the official Basic Catalog or its component and renderer-function generation pipeline.
- Removing low-level imported-catalog support from general agent and renderer function processors.
- Supporting arbitrary nested JSON Schema, generic command arguments, or every possible A2UI function return type through the new command derive.
- Registering commands from components or source component IDs.
- Adding custom A2UI envelopes, message fields, command routing metadata, retries, or renderer requirements.
- Automatically exporting unused Rust command definitions that are neither called nor explicitly declared by the view.
- Runtime view re-evaluation, hot handler replacement, dynamic catalog mutation, or component updates after mount.
- Preserving compatibility adapters for the old central registration and TypeScript-owned Todo command definitions.

## Further Notes

Todo command JSON is a runtime interoperability document, not a repository file. Rust owns runtime behavior and schema generation. Hosts deliver the collected documents directly to clients during connection bootstrap.

The shared collector is the key seam: runtime registration and exported JSON must come from one view walk and one command definition model. This prevents the exported contract from drifting from executable behavior.
