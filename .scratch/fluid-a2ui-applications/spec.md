# Spec: Fluid A2UI applications

Date: 2026-12-01
Status: ready-for-agent

## Problem Statement

A user or LLM needs to change an application's layout without losing its state or behavior. A client needs to choose how each A2UI component is rendered. An application also needs to appear inside another application without gaining access to the parent application's surface or browser realm.

The current high-level Rust application model does not support this cleanly. Component templates are fixed at mount. Rust transitions are attached to elements and dispatched by generated source component IDs. Current state is readable through standard A2UI data models, but high-level state changes depend on those element-scoped transitions. Standard A2UI agent function RPC exists, but it is not integrated with the high-level application's state and is not accepted by the WASM application entry point.

The workspace proposal adds editable interfaces, but its action compatibility rules still depend on fallback component IDs. Its proposed surface slot supplies logical composition only; it is not an iframe or a security boundary.

A2UI v1.0 is the only UI protocol. The solution must not introduce an SDUI envelope, custom A2UI fields, a parallel action protocol, a state-manifest protocol, or another interface-description language.

## Solution

Separate application behavior from the fallback view inside the Rust implementation while keeping standard A2UI as the complete external contract.

Application state remains a standard A2UI data model. Application commands use standard A2UI catalog functions and `callAgentFunction` messages, so they can be called without a source component. Views use standard A2UI components, data bindings, events, and function calls. Generated Rust argument types and action registration remove handwritten duplication without changing the wire format.

The static Rust view remains the fallback interface. A host can select a different standard A2UI interface revision and project it over the same current data model and application runtime. Applying an interface revision creates fresh renderer state but preserves the backend session and never replays actions.

Nested applications use separate message processors and independent lifecycles. An application-owned A2UI catalog may declare a shell surface-slot component. Its client view owns the nested mount. Untrusted nested applications require a sandboxed iframe and a transport that carries only standard A2UI messages.

No client is required to understand an SDUI-specific contract. A client that implements A2UI v1.0 can render the fallback surface, process data updates, and invoke application functions.

## User Stories

1. As an application author, I want to define owned Rust state, so that the application has one authoritative state machine.
2. As an application author, I want state serialized as a standard A2UI data model, so that every compatible client can read it.
3. As an application author, I want private Rust fields excluded from serialized state, so that implementation details are not exposed to clients.
4. As an application author, I want to register commands independently of views, so that changing a button or layout cannot change command identity.
5. As an application author, I want command declarations in an A2UI catalog, so that clients discover names and argument schemas through the standard protocol.
6. As an application author, I want generated command argument types, so that I do not duplicate catalog fields in handwritten Rust structs.
7. As an application author, I want command handlers to receive typed arguments, so that handlers do not parse component event context manually.
8. As an application author, I want pure transitions to return the next state, so that command behavior remains deterministic and testable.
9. As an application author, I want asynchronous effects to use the same command contract, so that I/O does not require a parallel action system.
10. As an application author, I want failed validation, transitions, effects, and serialization to preserve the previous state, so that failed commands are atomic within the application.
11. As an application author, I want a fallback A2UI view, so that any compatible client can use the application without an interface editor.
12. As an application author, I want the same behavior implementation on native Rust and WASM, so that deployment does not change application semantics.
13. As a client developer, I want to invoke an application command without rendering or referencing a source component, so that behavior is independent of elements.
14. As a client developer, I want function call IDs correlated with success or error responses, so that concurrent calls cannot be confused.
15. As a client developer, I want current state in snapshots and path-scoped data updates, so that rendering can resume without replaying commands.
16. As a client developer, I want to attach my own views to A2UI catalogs, so that the client controls rendering.
17. As a user, I want to rearrange and replace an application's layout, so that the interface matches my needs.
18. As a user, I want layout changes to preserve the current application session, so that my work is not lost.
19. As a user, I want to preview and roll back an interface revision, so that an invalid or unwanted change does not damage the live interface.
20. As an LLM authoring tool, I want standard A2UI catalogs, components, data bindings, and function schemas as input, so that I do not need another UI description language.
21. As an LLM authoring tool, I want invalid catalogs, components, paths, and function arguments rejected before application, so that model output cannot bypass validation.
22. As an interface editor, I want actions validated against their catalog function contracts, so that compatibility does not depend on generated component positions.
23. As an interface editor, I want list bindings checked in their declared template scope, so that relative paths are not applied to the wrong collection.
24. As a user, I want interface revisions and behavior revisions to be different operations, so that a visual edit cannot silently install new executable behavior.
25. As a workspace user, I want to open one application inside another, so that I can compose interfaces.
26. As a workspace user, I want child applications to keep independent connections, processors, and lifecycles, so that closing one child does not close another.
27. As a workspace user, I want two child applications to reuse the same surface ID without conflicts, so that surface identity remains application-local.
28. As a workspace user, I want moving a child window to preserve its runtime and renderer-local state where possible, so that rearrangement does not reload the application.
29. As a security-conscious user, I want untrusted child applications confined to sandboxed frames, so that they cannot access the parent DOM or navigate the parent page.
30. As a security-conscious user, I want navigation, popup, and other browser capabilities denied or mediated by the host, so that a child cannot escape its surface through renderer functions.
31. As a protocol integrator, I want every message crossing application, worker, transport, and iframe boundaries to be standard A2UI, so that no adapter needs SDUI-specific semantics.
32. As a maintainer, I want existing transports and official SDK processing reused, so that the implementation does not recreate protocol behavior.

## Implementation Decisions

### Protocol constraints

- Implement and use A2UI v1.0 directly. A2UI is the specification and the only UI protocol.
- Do not add custom envelopes, custom message fields, compatibility transforms, parallel action messages, state-manifest messages, or SDUI-specific renderer requirements.
- Use standard `createSurface`, `updateComponents`, `updateDataModel`, `deleteSurface`, action, function-call, function-response, and error messages as defined by A2UI.
- Keep transport identity outside A2UI messages in worker names, URLs, connections, and host-owned routing.
- Use official A2UI SDKs for renderer-side processing, expression evaluation, validation, function execution, and catalog behavior.
- Application-owned catalogs are permitted because custom catalogs are part of A2UI. Catalog IDs and function names must remain explicit where the specification requires them.
- Internal Rust builders, generated types, validation helpers, and authoring prompts are implementation details, not protocols. They must not add runtime requirements for an A2UI client.
- Do not create a state-schema manifest. Current interoperable state is the standard A2UI data model. If JSON Schema is generated internally for validation or LLM prompt context, it is an authoring artifact only and is never embedded in or required beside A2UI messages.

### Behavior and commands

- Make the high-level application own state, a command registry, and a fallback view as separate concerns.
- Use standard A2UI agent functions for authoritative application commands that must be callable without elements.
- Generate typed command registration from catalog function declarations. Generate object-argument types from the same catalog schemas used to validate calls.
- Keep application state and command arguments as different contracts even when their fields happen to match. State is application-owned output; arguments are validated client-owned input. Generated argument types avoid duplicate handwritten structs.
- Permit complex schemas without a safe Rust mapping to use validated JSON values rather than inventing replacement semantics.
- Let a view reference a command with a standard function-call action. The view does not own the command handler or define its identity.
- Remove high-level registration that keys authoritative Rust transitions by generated source component IDs. Low-level standard A2UI event support remains available to protocol producers.
- Accept the complete standard renderer-to-agent message union at the high-level native and WASM execution boundary. Do not silently drop function calls or responses.
- Integrate command execution with application state so one successful call can emit data-model updates and its correlated standard function response.
- Initial application commands return no separate result value; their success response uses the A2UI-compatible empty value and clients observe resulting state through data updates and snapshots. Existing result-returning agent functions remain available for operations that do not require this high-level state-transition contract.
- Emit committed data-model updates before the corresponding success response. A failed call emits no state updates and returns a correlated error response.
- Preserve serialized command execution within each session. Do not blindly retry commands whose effects may already have run.
- Keep external side-effect rollback limits explicit: state commits are atomic, but completed external effects cannot be rolled back.

### State and views

- Keep authoritative state changes behind validated commands. Do not accept renderer-originated `updateDataModel` messages because A2UI does not define that direction.
- Keep renderer-local input behavior defined by the official SDK. Local edits become authoritative only when supplied through a command.
- Continue emitting the smallest valid data-model updates. Preserve existing behavior for object-key removal and bound-value restoration.
- Keep snapshots complete and authoritative. A snapshot contains the current fallback surface and current data model without adding schema or management fields.
- Keep the fallback component template fixed at mount. Dynamic values, visibility, validation, formatting, and list membership continue to use standard bindings, expressions, functions, and child templates.
- Do not build a second high-level component-update runtime. Standard low-level `updateComponents` support remains available, while editable presentation is handled by host projection.
- Migrate the Todo application to typed catalog commands. Keep its validation in Rust and its renderer checks as standard A2UI checks.

### Editable interface revisions

- Represent an interface revision only as standard A2UI surface identity, catalog identity, and components. Current data remains in the backend data model, not in the revision.
- Project a selected revision over the current backend snapshot using a fresh official message processor.
- Preserve the backend runtime key and session during interface apply and rollback. Fresh renderer state does not imply fresh application state.
- Do not replay outbound actions or function calls during projection, preview, apply, rollback, or reconnection.
- Validate function names, catalog IDs, argument values, and bindings against standard A2UI catalogs and the current data model. Do not require a fallback source component ID for a catalog function command.
- Reject unknown or incompatible contracts without changing the live interface. Preview success does not prove that paths absent from the current data model are valid.
- Support optional internally generated authoring schemas for better validation and LLM context, but never make them part of the client protocol.
- While a revision is selected, backend fallback creation or component updates refresh the fallback interface but do not silently replace the selected revision.
- Revalidate an exposed revision after fallback behavior changes. Fail closed on incompatibility and offer rollback.
- Require stable template component IDs and correctly scoped relative bindings for editable dynamic lists. Do not route commands through positional expanded-row component IDs.
- Keep interface revisions separate from executable backend revisions. New commands, changed arguments, changed effects, or authoritative state-shape changes require a backend revision and its own preview and consent flow.

### Nested applications and isolation

- Use one message processor, connection, catalog set, and renderer lifecycle per child application mount.
- Keep child surface IDs unchanged. Separate processors allow different child applications to use the same ID safely.
- Define the shell surface slot in an application-owned A2UI catalog. Rust workspace state supplies only ordinary component properties such as a window ID.
- Keep workers, connections, processors, DOM references, credentials, and model streams out of serializable Rust state.
- Treat a direct DOM surface slot as logical composition only. Do not describe it as a security boundary.
- For untrusted applications, mount the child renderer in a sandboxed iframe with a separate or opaque origin. Do not combine same-origin access and script execution in a same-origin untrusted frame and call it isolation.
- Carry only standard A2UI messages across the iframe transport. Authenticate the frame source and route through a dedicated channel rather than adding routing fields to messages.
- Deny top navigation, unsolicited popups, parent DOM access, and other unused frame capabilities. Host-mediated external navigation requires a separate user-consent decision and does not change A2UI messages.
- Register only approved catalogs and renderer functions in each child. Apply network and content-security policy appropriate to the application's trust level.
- Closing or failing one child disposes only that child's resources. Moving a slot must not close its backend connection.
- Session IDs and surface IDs are routing values, not authentication or authorization. Deployed remote transports still require application-owned access control.

### Migration and documentation

- Replace pre-release high-level element-scoped command APIs directly; do not retain compatibility shims or parallel high-level APIs.
- Preserve low-level A2UI message types and standard event authoring.
- Update the existing workspace proposal so editable actions no longer depend on fallback source component identity and direct DOM slots are not described as hard isolation.
- Correct stale worker signatures and renderer names when updating the workspace proposal.
- Keep the reusable web package renderer-independent. Iframe and Svelte-specific mounting belong to applications or renderer packages.

## Testing Decisions

### Primary Rust seam

Test application behavior through the existing high-level mount, standard message handling, state, and snapshot interface. Tests must assert external A2UI messages and state transitions, not private registries or generated implementation details.

- Mount an application whose fallback view does not reference a declared command, invoke that command with standard `callAgentFunction`, and verify that it succeeds without a source component.
- Verify generated command argument types against catalog schemas, including rejection of missing, unknown, and wrongly typed fields.
- Verify pure commands, asynchronous effects, empty responses, correlated errors, and update-before-success ordering.
- Verify failed deserialization, validation, transitions, effects, and next-state serialization preserve the previous state.
- Verify private fields never enter snapshots or emitted data models.
- Verify snapshots and reconnects expose current state without replaying commands.
- Verify wrong-surface calls, unknown functions, wrong catalogs, duplicate call IDs, and stale responses follow the standard error and correlation rules.
- Verify native and WASM entry points accept the same standard renderer-to-agent messages.
- Migrate Todo tests from finding source component IDs in fallback components to invoking typed standard function calls directly.

Prior art already exists in the application action/effect tests, static mount and snapshot tests, function processor tests, WASM worker tests, and Todo integration tests. Replace assertions that require element-scoped high-level behavior; retain coverage for rollback, data updates, snapshots, list templates, and wrong-surface rejection.

### Interface projection seam

Test host projection through the existing transport and official message-processor connection. Use local streams or fake backends rather than adding a server or a new protocol fixture.

- Project a replacement interface over initial and later data models while preserving the same fake backend runtime.
- Invoke commands from completely different component layouts and verify identical backend transitions.
- Apply, reopen, and roll back revisions without resetting state or replaying outbound calls.
- Reject invalid catalogs, components, function arguments, bindings, and template scopes without modifying the live interface.
- Verify later fallback changes cannot silently replace or redirect a selected revision.
- Verify a client needs only standard A2UI inputs and catalogs; no SDUI metadata is present.

### Browser and iframe seam

Use the existing browser application mount for end-to-end validation. Do not unit-test official SDK internals.

- Open two nested applications that both use the same surface ID and verify independent actions and updates.
- Verify shared sessions synchronize only when their existing runtime keys match.
- Close, fail, reopen, and move one child without affecting another child or the parent workspace.
- Verify the child cannot access parent DOM, navigate the top page, or open an unapproved popup.
- Verify frame messages are standard A2UI and incorrect frame sources are rejected.
- Exercise the production build with browser automation after Vite, worker, transport, iframe, or bundle changes.

Run the relevant Rust and TypeScript checks sequentially. Run the complete workspace validation for these cross-language changes, followed by production preview validation. Report all remaining warnings and unrun checks.

## Out of Scope

- A new protocol, envelope, UI description language, state-manifest format, or custom A2UI message field.
- Arbitrary renderer-originated writes to authoritative application state.
- A second dynamic component runtime duplicating host interface projection.
- Result-bearing high-level state-transition commands beyond the initial empty-response command contract.
- LLM inference, provider credentials, or provider-specific client implementation in the protocol or Rust application runtime.
- Downloaded executable renderer components or implicit catalog trust.
- Application-state persistence, remote authentication implementation, or guaranteed SharedWorker termination.
- A general browser-capability broker beyond denying unsafe defaults and mediating explicitly required navigation.
- Compatibility shims for pre-release high-level element-scoped command registration.

## Further Notes

This specification supersedes two parts of the earlier workspace direction: editable action compatibility must not depend on fallback source component IDs, and a direct DOM surface slot must not be treated as hard isolation. The earlier goals of standard A2UI projection, independent child processors, preserved runtime sessions, no action replay, and host-owned revisions remain.

The core behavior work should precede editable-interface implementation. Otherwise interface projection would preserve the component coupling that this specification removes.

No state-schema sidecar is required for interoperability. Standard A2UI catalogs describe callable functions, and standard A2UI data models expose current state. Internal authoring artifacts may improve validation but must never become a second client contract.
