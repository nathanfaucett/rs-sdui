# Spec: Composable SDUI applications

Date: 2026-12-04
Status: ready-for-agent

## Problem Statement

An SDUI application currently has one root surface, one state type, and one fixed component tree. Its view and commands cannot be reused as an application inside another application. Developers can extract element functions, but doing so does not preserve application ownership, state isolation, command registration, snapshots, or lifecycle behavior.

The browser example therefore owns its application shell, instance collection, backend controls, connection state, and nested rendering in Svelte and TypeScript. This duplicates application concerns outside Rust and prevents a generic Rust-defined application from being composed into different hosts.

Two composition behaviors are needed. An isolated application must keep its own surface, state, commands, and lifecycle. A native inline application must instead contribute its components, state, and commands to the parent under a typed scope. Raw data-binding strings are not a safe or sufficient authoring interface for either behavior, especially when paths and command identities must be scoped.

## Solution

Make `Application<S>` the reusable composition unit and support two explicit composition modes:

- `embed` mounts an isolated application as a child canonical A2UI `Surface`. The child keeps independent state, commands, snapshots, and disposal. A generic `ApplicationHost` component in the host client places that child surface inside the parent view.
- `inline` places an application's native components in the parent surface. A typed field path selects the child state slot in the parent. The same scope prefixes component identities, data paths, and application command catalog identities.

High-level application authoring uses strict Rust state structs and derived typed paths and state slots. `DataBinding` remains a low-level A2UI wire type and escape hatch, not the normal SDUI path-authoring interface. Static fields, nested structs, and collection-template items all receive paths from the same derive model.

Local and remote embedded applications share the host-client rendering seam. The browser example can then declare its shell and application composition in Rust while TypeScript retains only generic rendering, transport adapters, and bundler entry points.

All wire behavior remains standard A2UI v1.0. The implementation does not define a custom component named `Surface`, alter canonical `Surface` behavior, or add custom A2UI envelopes or message fields.

## User Stories

1. As an application developer, I want to reuse one `Application<S>` as a composition unit, so that its view and commands do not need to be copied into another application.
2. As an application developer, I want to embed an application by name, so that it keeps independent state and behavior inside my parent view.
3. As an application developer, I want to embed several instances of the same application type, so that each instance has an independent surface and state.
4. As an application developer, I want embedded applications to compose recursively, so that application hierarchies have no special depth limit.
5. As an application developer, I want child actions routed by standard surface identity, so that same-named commands in different children cannot interfere.
6. As an application developer, I want a complete recursive snapshot on reconnect, so that every embedded child resumes with its current independent state.
7. As an application developer, I want child surfaces disposed with their parent, so that application hierarchies do not leak runtime resources.
8. As an application developer, I want to add, remove, and reorder embedded applications through parent state changes, so that dynamic application collections remain declarative.
9. As an application developer, I want stable child identities preserved during reconciliation, so that reordering or updating configuration does not reset child state.
10. As an application developer, I want duplicate child identities rejected without partial updates, so that message routing remains unambiguous.
11. As an application developer, I want to inline an application through a typed parent field, so that its components render natively in the parent surface without a host component.
12. As an application developer, I want inlined state stored in the selected parent field, so that the parent owns and serializes the complete inline data model.
13. As an application developer, I want inline bindings prefixed automatically, so that child views work at the root or under any supported parent field without string edits.
14. As an application developer, I want inline component identities scoped automatically, so that multiple instances do not produce duplicate component references.
15. As an application developer, I want inline command handlers to read and replace the selected child field, so that existing typed child transitions and effects remain reusable.
16. As an application developer, I want inline command failures to roll back the complete parent transition, so that parent and child state cannot diverge.
17. As an application developer, I want inline command catalogs scoped by instance, so that identical child command names dispatch to the correct parent field.
18. As an application developer, I want official renderer functions to remain unscoped, so that Basic formatting, validation, and local behavior keep their standard semantics.
19. As an application developer, I want strict derived paths for struct fields, so that Serde renaming and nested state shapes remain compile-time checked.
20. As an application developer, I want a derived state slot to combine path and field access, so that I do not duplicate a field name in bindings, getters, and setters.
21. As an application developer, I want collection templates to provide typed item paths, so that relative item bindings do not require raw `DataBinding` construction.
22. As an application developer, I want scoped paths inside formatting templates and command arguments, so that no absolute expression accidentally reads the parent root.
23. As an application developer, I want an inline parent slot to own initial child state, so that there is one unambiguous initial data model.
24. As a host-client maintainer, I want a generic `ApplicationHost` component, so that any embedded surface can be rendered without application-specific Svelte code.
25. As a host-client maintainer, I want `ApplicationHost` to resolve child surfaces progressively, so that valid parent and child messages can arrive in normal stream order.
26. As a host-client maintainer, I want the host catalog to use a string surface reference rather than a component reference, so that cross-surface composition follows A2UI validation rules.
27. As a host-client maintainer, I want local and remote embedded applications to share one rendering concept, so that transport selection does not change application views.
28. As a browser maintainer, I want remote application, backend, session, and connectivity declarations to come from Rust, so that the example shell has no application-specific Svelte state.
29. As a browser maintainer, I want generic adapter registration and worker entry points as the only remaining TypeScript application glue, so that bundler requirements do not force UI declarations into TypeScript.
30. As a browser user, I want existing shared sessions, independent sessions, offline behavior, and snapshot recovery to work through the generic host, so that composition does not regress transport behavior.
31. As a protocol maintainer, I want every application root to use the canonical `Surface` created by `createSurface`, so that the implementation remains A2UI v1.0 compliant.
32. As a protocol maintainer, I want no custom message fields or private host-to-runtime action channel, so that standard processors and transports retain their meaning.
33. As a reviewer, I want public mount, message, snapshot, and host-rendering tests, so that composition is verified through behavior rather than private registries.
34. As a maintainer, I want superseded application authoring paths replaced directly, so that parallel scoped-path and composition models cannot drift.

## Implementation Decisions

### 1. Composition unit and modes

- `Application<S>` is the reusable unit for standalone mounting, `inline`, and local `embed`. It retains its state type, view definition, command declarations, and initial-state behavior.
- `inline` and `embed` are the only public composition terms. Do not use `unwrap`, which has unrelated Rust semantics.
- `inline` contributes components and commands to the nearest enclosing surface. It never creates a child surface or requires `ApplicationHost`.
- `embed` creates an isolated child application runtime and a child canonical surface. The child never serializes its state into the parent data model.
- The modes compose recursively. An embedded application can inline children, and an inlined view can declare an embedded child owned by the nearest enclosing surface runtime.
- A remote application declaration is an adapter value that supports `embed` without pretending to own local Rust state. It uses the same host-rendering seam with an independent processor and transport connection.
- Replace superseded high-level authoring interfaces directly. Do not retain parallel composition APIs or compatibility shims.

### 2. Typed paths, slots, and view scopes

- Keep `A2uiData` as the strict state-path derive. Extend its generated path values rather than introducing string-based scope construction.
- A derived struct path also acts as a typed state slot. It carries the serialized JSON Pointer and typed read/replace access from the root state to the selected field.
- State-slot typing checks both root and selected state types. A child application cannot be inlined into an incompatible parent field or through a slot belonging to another root type.
- Serde field names, renaming, flattening, skipping, nested structs, options, and existing collection-path behavior determine the serialized path. Rust field access determines the lens; neither side is handwritten separately.
- Introduce a view scope that supplies the current typed paths and composition metadata without exposing current state, component IDs, or surface IDs to the view.
- Standalone and embedded root views receive a root scope. Inline views receive the selected parent slot's scope. View evaluation remains synchronous and state-independent.
- Collection templates accept a typed item-view callback. The callback receives the item's generated path type with a relative collection scope, replacing raw relative `DataBinding` construction in high-level applications.
- `DataBinding` remains available in the low-level protocol crate and as an explicit advanced escape hatch. High-level examples and applications use derived paths for fields and template items.
- All absolute path production uses the active scope, including dynamic function arguments, validation rules, action context, and paths embedded in formatting templates. Do not rewrite serialized component JSON after view construction.
- Provide a typed way to render scoped paths into formatting-template syntax. A literal root path in a reusable view is invalid unless the view intentionally requests the nearest surface root.

### 3. Inline applications

- `Application<Child>::inline` accepts a typed slot selecting `Child` inside the parent state and returns a composable native view.
- The selected parent slot owns initial child state. The child application's standalone initial value is not separately mounted or merged. Parent state construction can reuse the child's public initial-state value when desired.
- Inline components flatten directly into the parent component list. Their generated component IDs include the deterministic inline scope, while applications continue to avoid manually selected component IDs.
- Every child absolute binding is prefixed by the slot path. Relative template bindings retain standard A2UI collection-scope behavior.
- Child pure transitions and effects execute against the selected child field through its typed lens. Their result replaces that field and produces the next complete parent state.
- Parent validation, serialization, state commit, rollback, bound-path refresh, and correlated response ordering apply to the complete transition. A child failure emits no partial parent or child data update. Existing external-effect rollback limits remain unchanged.
- Scope each inline application's agent command catalogs with a deterministic, escaped instance identity derived from the base catalog and slot. Keep function names unchanged.
- Do not scope official Basic or other renderer-function catalogs. Application command catalog scoping must not change renderer-side function resolution.
- Catalog export, mount registration, direct component-free calls, and rendered actions all use the same scoped definitions. Duplicate scoped identities and conflicting registrations fail before initial messages are emitted.
- Initial inline support covers static named struct fields and composition beneath those fields. Dynamic inline collections are not implied by ordinary list-template support.

### 4. Embedded applications and surfaces

- `Application<Child>::embed` accepts a stable static name or a typed string path used by an embedded collection. It contributes an `ApplicationHost` declaration and child runtime definition to the enclosing view.
- Local child surface IDs are derived from the enclosing surface identity and stable embed identity. They must be globally unique within the shared renderer processor.
- Each embedded application mounts with its own initial state, view scope, command registry, catalog set, and canonical `Surface`.
- Initial mount and snapshot return deterministic parent-before-child standard `createSurface` messages for the complete live hierarchy. No child messages are emitted after a failed mount.
- Incoming messages route by `surfaceId` to exactly one mounted application. Child responses and data updates retain that child identity. Unknown or wrong-surface calls retain standard correlated errors.
- Catalog export and runtime bootstrap recursively aggregate declarations. Identical documents are delivered once; conflicting documents for one catalog ID fail validation.
- Closing a hierarchy disposes descendants before their parent and emits corresponding standard `deleteSurface` messages in deterministic order.
- Parent commands never implicitly read or mutate embedded child state. Embedded isolation can only be changed through explicit application behavior.

### 5. Dynamic embedded collections

- An embedded declaration inside a typed collection template uses an item field as its stable child surface identity. The parent stores only child configuration, never embedded child state.
- After a parent transition, the runtime reads the desired embedded collection from the candidate parent state and reconciles children by surface identity.
- A new identity mounts a fresh child from the declared application definition. An existing identity preserves its mounted state. A removed identity disposes its child. Reordering does not affect identity or state.
- Changing an identity is a removal plus an addition. Duplicate, empty, or otherwise invalid identities fail reconciliation with an actionable error.
- Reconcile and validate the complete candidate hierarchy before committing the parent transition or emitting messages. Failure preserves the previous parent state and child runtimes.
- For a successful mixed update, emit child deletions first, parent data-model updates second, and child creations third. Emit the correlated command response last. This keeps removed children available until their hosts disappear and lets new hosts render placeholders before child creation.
- Reconnection snapshots contain every currently mounted child exactly once, independent of collection order changes since the original mount.
- Dynamic application-type selection within one template is not supported. One declaration defines the application type for every item in that embedded collection.

### 6. ApplicationHost catalog and Svelte rendering

- SDUI owns one versioned `ApplicationHost` component catalog shared by Rust declarations and the generic host client. It is infrastructure, not application-specific catalog JSON.
- The catalog never declares `Surface`. Every application root continues to use the canonical `Surface` implicitly created by `createSurface`.
- `targetSurfaceId` is a string or dynamic string property. It is not a `ComponentId`, because A2UI component references are valid only within one surface.
- The host component may appear beside Basic components through component-level `@catalogId` resolution. Its schema and executable view are registered before the first host surface is processed.
- The generic Svelte host maintains a processor-scoped surface registry. `ApplicationHost` resolves its target reactively, renders a placeholder while absent, mounts the existing `A2uiSurface` implementation when available, and disposes only host-owned resources on removal.
- Child surfaces use the existing official processor and node resolver. The host does not copy component models, rewrite bindings, or proxy command calls.
- Application command catalogs delivered during bootstrap remain schema-only. Built-in Basic and `ApplicationHost` catalogs retain executable views and functions and are not replaced by schema-only bootstrap documents.

### 7. Remote embedded applications

- A remote application declaration supplies an application key, backend key, session identity, desired connectivity, and host surface configuration through Rust view declarations and typed paths.
- The generic host client resolves those keys through registered transport factories. Application-specific TypeScript catalogs, command adapters, view components, and session state are prohibited.
- A remote host creates an independent processor and connection for its remote application. Surface uniqueness requirements are processor-scoped; local and remote runtimes do not share mutable surface state.
- Backend, session, or connectivity changes dispose the old remote renderer and connection before applying a fresh snapshot. Never apply `createSurface` to a processor that already contains that surface.
- Existing SharedWorker naming and WebSocket URL rules retain session routing. Worker module URLs remain statically analyzable bundler entry points.
- Observed remote status reaches Rust only through ordinary declared A2UI function-call actions with resolved arguments. The host adds no private action envelope or hidden state channel. Desired connectivity remains distinct from observed connection status.
- Remote command implementations stay on their backend. Remote catalog bootstrap still delivers declarations before the first remote surface.
- Remote persistence, authentication, retry policy, and cross-runtime transactions remain application-owned and are not inferred by composition.

### 8. Runtime and WASM interfaces

- Public application mount, export, snapshot, message handling, and close operations represent a complete mounted hierarchy where embedding is present. Single-surface applications retain their current external behavior.
- WASM exports and worker helpers serialize complete recursive initial messages, snapshots, catalog documents, and update sequences without exposing Rust callback implementations.
- Native and WASM targets preserve their current effect concurrency rules. Type erasure for heterogeneous embedded children does not weaken native `Send` requirements or introduce shared mutable state between children.
- Mounted child lookup and message routing are runtime implementation details. Public tests use standard messages rather than erased child types or private maps.
- Static component-tree rules remain unchanged for standalone and inline applications. Dynamic embedding creates and deletes whole child surfaces rather than introducing parent `updateComponents` after mount.

### 9. Browser example migration

- Declare the page heading, explanatory content, instance controls, and application composition in Rust views and state.
- Replace application-specific Svelte shell components with the generic host client. Remove local instance arrays, backend selection state, session validation state, and manual nested renderer ownership from Svelte.
- Keep only generic bootstrap, transport-factory registration, styles, and statically required worker entry modules in TypeScript.
- Preserve two initial instances, add/remove behavior, backend selection, session editing, desired offline/online control, observed status, shared-session synchronization, independent sessions, and fresh-snapshot recovery.
- Demonstrate both native inline composition and isolated embedded composition without maintaining a second demo-specific command or catalog source.

### 10. Documentation and protocol boundaries

- Document `inline` as native shared-surface composition and `embed` as isolated child-surface composition, including initial-state ownership and failure semantics.
- Document derived state slots and typed template item paths as the default high-level authoring model. Keep low-level binding documentation clearly separate.
- Explain that `ApplicationHost` is a spec-compliant custom component, while parent-child surface relationships and reconciliation are SDUI runtime behavior rather than A2UI-standard hierarchy features.
- Cite the stable A2UI v1.0 rules for canonical `Surface`, globally unique surface IDs, same-surface component references, mixable catalogs, and surface-addressed actions.
- Keep runtime catalog bootstrap documented as transport-level handshake behavior outside A2UI message envelopes.
- Update all affected application, host-client, browser, and validation guides in the same change. Remove obsolete authoring instructions rather than maintaining parallel guidance.

## Testing Decisions

### Primary seams

Use the public application authoring, catalog-export, mount, snapshot, message-handling, and close interfaces as the primary Rust test seam. Assert externally visible component JSON, catalog JSON, data-model messages, surface lifecycles, state changes, correlated responses, and rollback. Do not inspect typed-lens internals, erased child storage, private command maps, or surface-registry storage.

Use the generic host-client mount interface as the browser rendering seam. Feed it standard catalog documents and A2UI messages, trigger real view actions, and assert nested rendering and outbound standard messages. Retain production browser validation as the final transport and bundle seam rather than adding tests for official SDK internals.

Use compile-time derive tests only for constraints that must fail during compilation: incompatible root or child slot types, invalid field access, incorrect template item paths, missing command arguments, and unsupported state definitions.

### Rust composition coverage

- A standalone application retains its existing root paths, component JSON, catalogs, commands, and snapshots under the scoped-view model.
- Two inline instances of one child type render distinct native components and data prefixes in one parent surface without an `ApplicationHost`.
- Inline state slots respect Serde names, nested structs, and typed read/replace behavior. Invalid parent/child combinations fail compilation.
- Inline pure transitions and effects update only the selected child field, emit correctly prefixed parent data updates, and preserve the other instance.
- Inline direct calls and rendered actions share scoped command catalogs. Duplicate identities and registration conflicts fail before messages.
- Inline child failure, parent serialization failure, and effect failure preserve the complete previous parent state and emit no partial updates.
- Scoped paths appear correctly in validation rules, command arguments, action context, and formatting-template expressions.
- Typed collection templates generate correct relative item paths without high-level raw binding construction.
- Static embedding mounts a parent and two independent children of the same type, routes each child's actions by surface ID, and returns complete deterministic snapshots.
- Recursive inline/embed combinations route to the nearest correct state owner and preserve both isolation models.
- Duplicate surface identities, incompatible catalogs, invalid child views, and mount failures return no partial hierarchy messages.
- Closing a hierarchy emits deterministic descendant-before-parent deletion and prevents later calls to disposed children.
- Dynamic embedded additions, removals, reordering, identity changes, and duplicate identities follow the reconciliation and message-order rules.
- A failed dynamic reconciliation preserves parent state and every existing child runtime without emitting a success response.
- Recursive catalog export and bootstrap are deterministic, deduplicate identical declarations, and reject conflicting declarations.

### Host and remote coverage

- `ApplicationHost` validates against its custom catalog, does not define `Surface`, and treats its target as a surface string rather than a same-surface component reference.
- A host rendered before its child shows a placeholder, resolves the child on `createSurface`, renders its real Basic components, and clears it on `deleteSurface`.
- Multiple hosts resolve distinct child surfaces through one official processor without copied models or rewritten bindings.
- Bootstrap never replaces executable built-in catalogs with schema-only documents and finishes before component validation.
- A remote host creates and disposes independent processors and connections when typed Rust backend, session, or connectivity state changes.
- Remote status arrives through declared standard function calls and does not use a private channel.
- Existing worker and WebSocket tests preserve session synchronization, isolation, outbound action envelopes, catalog ordering, and fresh-snapshot recovery.
- Production browser checks exercise Rust-declared shell controls, local nested surfaces, remote backends, add/remove, offline/online behavior, and reconnection with no application-specific Svelte shell.

### Prior art and validation

- Extend existing high-level application, static-mount, command, Todo integration, custom-catalog, Svelte surface, worker, WebSocket, and browser integration tests rather than adding private-registry test suites.
- Retain existing A2UI JSON compatibility assertions and official SDK validation as conformance evidence.
- Run the complete sequential Rust and TypeScript validation required for shared cross-language changes.
- Validate production assets and behavior through the production preview and browser automation. Stop preview processes after validation and report all warnings or unverified behavior.

## Out of Scope

- Defining a custom `Surface` component, modifying canonical `Surface`, or placing protocol `Surface` entries in component-update lists.
- Adding custom A2UI envelopes, message fields, cross-surface component references, private host action messages, or renderer-side Rust implementations.
- Removing low-level `DataBinding` support from the protocol crate or prohibiting its explicit advanced use.
- Dynamic inline collections, map-selected inline state, runtime-selected inline application types, or per-item generated command catalogs.
- Implicit state sharing or direct parent access to embedded child state.
- Hot view re-evaluation, hot handler replacement, dynamic inline component updates after mount, or arbitrary runtime catalog mutation.
- Distributed transactions, persistence, authentication, retry policy, or exactly-once effects across local or remote applications.
- Redesigning or replacing the official Basic Catalog and its renderer functions as part of composition.
- Preserving compatibility shims for superseded high-level view, raw-path, registration, or application-specific browser-shell APIs.

## Further Notes

A2UI v1.0 supplies the required isolation primitives: independent surfaces, per-surface data models, globally unique surface identities, surface-addressed calls, custom catalogs, and mixable component catalogs. It does not standardize nested surface layout or parent-child lifecycle. SDUI owns those policies through `ApplicationHost` and its mounted hierarchy while emitting only standard protocol messages.

The typed state slot is the key inline seam: one derived value connects Rust field access, serialized paths, and command adaptation. The mounted surface hierarchy is the key embed seam: one runtime routes standard messages while the generic host renders by surface identity. Keeping these seams separate prevents inline state scoping and embedded isolation from becoming conflicting special cases.
