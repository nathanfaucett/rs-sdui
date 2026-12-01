# Spec: Static Application Templates with Mount-owned Surface IDs

Date: 2026-11-30
Status: ready-for-agent

## Problem Statement

Application authors can currently write views whose component trees and callbacks depend on application state. The runtime evaluates those views again after every action and emits component changes. This permits unstable action source IDs, changing callback contracts, unnecessary tree walks, and interfaces that diverge from their initial declarative definition.

The application also owns its surface ID even though the mount determines where that application appears. This duplicates identity across application and mount configuration. Component IDs use a fixed root-based positional format that is not suitable as a general mount-generated identity contract.

The Todo application already follows the desired model: its complete component tree is fixed, list changes use data-bound templates, visibility uses bindings, and actions emit only data-model changes. The library does not enforce that model. Authored applications can accidentally depend on dynamic rendering instead.

## Solution

Make application authoring a one-shot template model. An unmounted application contains initial state, a catalog, and declarative view template functions. It contains no surface ID or component IDs. Its view template functions do not receive current application state.

Mounting consumes the unmounted application, accepts the surface ID from the mount caller, invokes the supplied view functions once, walks the view tree once, generates component IDs, extracts and type-checks callbacks, serializes the initial state, validates the complete result, and emits one standard `createSurface` message.

The mounted runtime contains only current state, fixed components, fixed binding metadata, extracted callbacks, and mount-owned surface identity. Actions execute callbacks and emit only `updateDataModel` messages. Snapshots reuse the fixed components and callbacks with current state. Neither actions nor snapshots invoke view template functions or walk the view tree again.

Use deterministic, unique, UAX #31-compatible component IDs based on child keys where an existing authoring relation supplies them and child indices otherwise. Encode key segments unambiguously so every generated ID passes standard A2UI validation without an SDK patch. Keep the A2UI-required reserved `root` component ID inside the mount layer. In this specification, “surface ID” always means the mount-selected identity formerly called the application root ID. It does not mean the reserved A2UI component ID.

Replace the existing API directly. Do not retain dynamic rendering, compatibility shims, legacy modules, migrations, feature flags, parallel API versions, or a second static mode.

## User Stories

1. As an application author, I want to declare a view template without receiving current state, so that I cannot make the mounted component tree state-dependent.
2. As an application author, I want typed state paths in my template, so that values can change without changing component definitions.
3. As an application author, I want data-bound list templates, so that collection changes do not require server-side component generation.
4. As an application author, I want data-bound visibility and expressions, so that conditional interfaces remain declarative and static.
5. As an application author, I want to declare events beside components, so that the interface and its behavior remain easy to understand.
6. As an application author, I want callbacks extracted during mount, so that action dispatch does not rebuild the view to find behavior.
7. As an application author, I want callback state types checked during mount, so that an invalid application fails before its surface is published.
8. As an application author, I want duplicate event handlers detected during mount, so that action dispatch cannot become ambiguous later.
9. As an application author, I want mount to supply the surface ID, so that my reusable application definition does not own deployment identity.
10. As an application author, I want component IDs generated for me, so that I cannot create duplicate IDs or inconsistent child references.
11. As an application author, I want deterministic component IDs, so that action source IDs remain stable for the same declared tree.
12. As an application author, I want unique UAX #31-compatible component IDs, so that nested identity is readable and standard A2UI renderers accept it.
13. As an application author, I want the same authoring model on native Rust and WASM, so that transport selection does not change interface semantics.
14. As a runtime integrator, I want mount to invoke view functions exactly once, so that later actions cannot execute template construction code again.
15. As a runtime integrator, I want a distinct mounted runtime, so that operations which require a mounted surface are unavailable before a successful mount.
16. As a runtime integrator, I want the mounted runtime to contain no view function, so that re-rendering is impossible rather than merely discouraged.
17. As a runtime integrator, I want actions to emit only data-model updates, so that an authored application cannot replace its interface after mount.
18. As a runtime integrator, I want snapshots to reuse fixed component definitions, so that reconnecting a renderer cannot execute template code or produce different action contracts.
19. As a runtime integrator, I want snapshots to contain current state, so that reconnect and session recovery continue to work.
20. As a runtime integrator, I want action surface validation to use the mount-supplied surface ID, so that actions for another surface are rejected.
21. As a runtime integrator, I want close to delete the mount-selected surface, so that lifecycle messages retain standard A2UI behavior.
22. As a runtime integrator, I want a new mount to perform a new one-shot materialization, so that mount lifecycle behavior is explicit and repeatable.
23. As a browser integrator, I want worker startup to supply the surface ID before initial messages are generated, so that WASM and native execution have the same ownership boundary.
24. As a browser integrator, I want renderer adapters to consume the incoming surface identity, so that they do not independently invent or rewrite application identity.
25. As a server integrator, I want WebSocket session construction to supply the surface ID at mount, so that application definitions remain reusable across session owners.
26. As an A2A integrator, I want new and restored sessions mounted with an explicit surface ID, so that recovery does not reintroduce application-owned identity.
27. As a Todo user, I want all existing add, edit, complete, reopen, delete, filter, validation, and clear-completed behavior to remain working, so that stricter authoring does not reduce functionality.
28. As a browser user, I want shared-session synchronization and reconnection to remain working, so that static rendering does not change transport behavior.
29. As an interface author, I want stable component and event contracts after mount, so that an editable interface cannot be invalidated by backend state changes.
30. As a maintainer, I want structural component diffing removed from the application runtime, so that there is one rendering model to test and document.
31. As a maintainer, I want standard `UpdateComponents` wire support retained outside the application runtime, so that A2UI protocol support is not confused with application authoring behavior.
32. As a maintainer, I want documentation and examples to teach only the static template model, so that new applications do not copy a deprecated pattern.
33. As a maintainer, I want no compatibility layer or migration path, so that the codebase contains one clear application lifecycle.
34. As a reviewer, I want tests through the public application API and standard A2UI messages, so that enforcement is verified through observable behavior rather than private walker functions.

## Implementation Decisions

- Replace the current state-dependent view function contract. View template functions receive no current application state and no surface ID. They compose declarative elements, typed state paths, expressions, events, and effects.
- Keep initial application state in the unmounted application definition. Mount serializes that state into the initial A2UI data model and transfers ownership to the mounted runtime.
- Use separate unmounted and mounted types. Mount consumes the unmounted definition and returns the mounted runtime only after complete validation succeeds.
- The mounted type exposes action handling, snapshots, state inspection, and close. It does not retain or expose the supplied view template functions.
- Mount accepts the surface ID from its caller. The unmounted application constructor does not accept a surface ID, root ID, or component ID.
- Use the mount-supplied surface ID in `createSurface`, every `updateDataModel`, `deleteSurface`, action validation, snapshots, and renderer-function correlation where the existing application runtime owns that behavior.
- Invoke all supplied view and nested component functions during mount only. Walking, ID generation, handler extraction, binding discovery, and initial message generation are one mount operation.
- Flatten the complete declared tree into standard A2UI components during mount. Extract Rust-only callbacks into a fixed source-component-and-event registry. Serialize only standard events and function calls into A2UI JSON.
- Validate callback state types and duplicate handler keys during mount. An invalid template produces no mounted runtime and no partial surface.
- Discover absolute data bindings during mount and retain them as fixed metadata. Actions use this set to refresh renderer-local bound values without inspecting a newly generated view.
- After an action, run the extracted callback, validate and serialize the next state, diff previous and next data, commit atomically, and emit only data-model updates. Preserve existing rollback behavior for action, effect, and serialization failures.
- Do not evaluate view functions, regenerate component IDs, re-extract callbacks, rediscover bindings, validate a next view, or emit `UpdateComponents` after an action.
- Build snapshots from fixed components and current data. Snapshotting does not invoke template code or change lifecycle state.
- A close emits `deleteSurface`. A later mount is a separate one-shot mount operation with its own supplied surface ID and materialization.
- Generate deterministic component IDs during mount. Use existing child keys when available and child indices otherwise. Append `_i<index>` for indices and `_k<byte-length>_<key>` for keys. The length prefix prevents collisions when keys contain underscores, and every complete ID is UAX #31-compatible. Do not add random UUID generation or a UUID dependency.
- Component IDs must be unique within their surface. The mount-selected surface ID supplies the outer identity scope. Do not require global component ID uniqueness across independent surfaces.
- Keep the reserved A2UI v1.0 component ID `root` as a mount implementation detail because the standard Surface container requires it. Application authors neither select nor see it as surface identity. Generate descendant IDs with the UAX #31-compatible key/index scheme.
- Validate generated component IDs as UAX #31 identifiers and validate all generated references. Keep catalog component-name validation separate from component ID validation. Standard official SDKs must accept the generated IDs without local patches.
- Do not let the high-level authoring API supply component IDs. The low-level A2UI wire API remains available for protocol code and is not an application-template escape hatch.
- Assign one stable component ID to a disconnected list template. Data rows do not cause backend generation of new component IDs.
- Remove structural component diffing and dynamic conditional-component support from the application runtime. Replace conditional structure with static components and data-bound visibility, and replace dynamic lists with data-bound templates.
- Keep `UpdateComponents` and related standard message handling in the low-level protocol and transport integrations. Only the high-level application runtime loses the ability to emit component changes.
- Update the native JSON entry point, WebSocket session owner, WASM export and worker startup, and A2A session creation/restoration to supply surface identity at mount.
- Give each runtime one surface-ID owner. Renderer and transport adapters consume standard messages and must not rewrite, namespace, or independently generate a second application surface identity.
- Update the browser renderer adapter to use the created surface from the processor rather than requiring a duplicate configured application surface ID where it mounts one application surface.
- Preserve the existing transport-independent design. Do not add transport, executor, rendering, or expression-evaluation responsibilities to the application runtime.
- Update all application examples, quick starts, application guides, worker documentation, A2A examples, and tests to use mount terminology and static templates only.
- Replace the API and all call sites directly. Do not add aliases, deprecated methods, adapters for the old constructor, legacy start behavior, or migration documentation.

## Testing Decisions

- Use the public application authoring and mounted-runtime API as the primary test seam. Observe initial messages, action updates, snapshots, state, close messages, and public errors. Do not test private flattening, binding collection, or diff helpers directly.
- Follow the existing application integration-test prior art: construct an application, mount it, serialize standard A2UI messages, discover action source IDs from those messages, dispatch standard actions, and inspect the results.
- Verify that the unmounted application accepts no surface ID and that mount emits `createSurface` with the exact caller-supplied surface ID.
- Verify that a small nested tree produces unique UAX #31-compatible component IDs and that every child, template, and action source reference resolves to an emitted component. Include keys containing underscores to prove that the encoding cannot collide. Include one exact wire-shape assertion without tying every test to the full ID layout.
- Verify that the reserved A2UI entry component remains protocol-compliant while authored descendants use the generated ID scheme.
- Verify that repeated mounts of the same template produce the same component IDs and action source IDs. Do not use random IDs in tests or production mount generation.
- Use a test-only invocation counter around a supplied view function to prove that mount calls it once and that actions, failed actions, snapshots, and state inspection do not call it again.
- Prove that callback state-type errors and duplicate handlers fail mount before a surface is emitted. Prove that valid callbacks continue to dispatch by generated source component ID and event name.
- Replace the existing conditional-component tests with static declarative alternatives. Use data-bound visibility for conditional content and a data-bound list template for collection changes.
- Assert that every successful application action emits no `UpdateComponents`, including actions that add or remove list data and actions that change visibility conditions.
- Assert that snapshots always contain byte-equivalent component definitions to the mounted surface, current application data, identical component IDs, and no additional template evaluations.
- Retain tests for path-scoped scalar and array updates, parent-object replacement after key removal, bound-path refresh after renderer-local input changes, no-op transitions, and unchanged unbound state.
- Retain rollback tests for failed actions, failed effects, and invalid next-state serialization. These failures must not change fixed components, callbacks, or committed state.
- Verify that wrong-surface actions are rejected against the mount-selected ID and that close emits `deleteSurface` for that same ID.
- Verify that a fresh mount performs exactly one new materialization and can use the surface ID supplied for that mount. Do not preserve the old restart test as an implicit re-rendering contract.
- Update existing Todo integration tests to mount with a test-owned surface ID and to discover generated action source IDs from initial JSON. Keep their current assertions that Todo actions never change components.
- Update existing worker, WebSocket, and A2A integration tests to prove that their runtime owners pass surface identity into mount and that initial messages, snapshots, actions, and close use that identity. Do not add new internal test-only APIs for these adapters.
- Exercise both WASM and native paths through their existing external contracts. Confirm identical static-rendering behavior and no custom A2UI fields or envelopes.
- Run the full shared and cross-language validation sequence: workspace Rust tests with all features, workspace Clippy for all targets and features, TypeScript checks, and the production build. Run commands sequentially and report all warnings.
- Validate the production browser example through the production preview and Playwriter. Exercise Todo behavior, two synchronized instances, independent sessions, and reconnect snapshots. Confirm that actions do not produce component updates and that the browser console has no new errors. Stop preview processes afterward.

## Out of Scope

- Changing the A2UI v1.0 wire protocol, its reserved Surface container, standard message shapes, or renderer expression semantics.
- Allowing application authors to select surface IDs, component IDs, or the reserved A2UI component entry ID.
- Random UUID v7 generation, a new UUID dependency, or globally unique component IDs across independent surfaces.
- A new component-key authoring system where no key already exists. Child indices are sufficient for those relations.
- Multiple surfaces owned by one application instance. Separate mounted applications retain separate identities and state.
- Dynamic application-driven component updates, component deletion messages, or structural view diffing.
- Removing standard `UpdateComponents` support from low-level protocol, transport, recovery, or renderer code that must remain A2UI-compatible.
- Proving arbitrary Rust builder code or callbacks pure. The enforced boundary is one-shot template evaluation and immutable mounted component definitions.
- New transport types, executor selection, renderer-side expression evaluation, catalog negotiation, or native rendering.
- Todo visual changes, catalog changes, Svelte view rewrites, or unrelated workspace and interface-projection features.
- Compatibility shims, deprecated APIs, legacy modules, migrations, feature flags, protocol versions, or parallel static and dynamic application runtimes.

## Further Notes

The existing Todo application is the behavioral reference for this model. Its current tests already demonstrate that complete user interactions require no component updates. The work primarily makes that guarantee structural and moves identity and materialization to mount.

Static component definitions do not mean a static-looking interface. Text, values, validation, formatting, visibility, list membership, and other renderer-evaluated data can continue to change through standard A2UI bindings and functions.

Stable generated source component IDs are part of the action contract. Deterministic key/index-based IDs are preferred over random UUIDs because they support reproducible messages, action dispatch, snapshots, recovery, and later interface authoring without additional identity mapping.
