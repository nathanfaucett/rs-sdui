# 01: Enforce one-shot static application mount

**What to build:** Application authors define state and a state-independent declarative template without surface or component identity. Mount consumes that definition, accepts a surface ID, materializes the template once, and returns a mounted runtime whose actions and snapshots change only data.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] The unmounted application accepts no surface ID, root ID, or component ID, and its view template functions receive no current application state.
- [x] Separate unmounted and mounted types make action handling and snapshots unavailable before a successful mount.
- [x] Mount consumes the unmounted definition and returns a mounted runtime only after complete template, callback, binding, state, and message validation succeeds.
- [x] Mount invokes supplied view and nested component functions exactly once, walks the tree once, generates IDs, extracts typed callbacks and fixed binding metadata, serializes initial state, and emits one standard `createSurface`.
- [x] Generated component IDs are deterministic, unique within the surface, and UAX #31-compatible using unambiguous child keys or child indices; no random UUID dependency or SDK patch is introduced.
- [x] The A2UI-required reserved `root` component ID remains a mount implementation detail, and all generated child, template, and action source references resolve correctly.
- [x] Invalid callback state types, duplicate handlers, invalid templates, and invalid initial state fail mount without publishing a partial surface.
- [x] The mount-supplied surface ID is used for initial messages, action validation, data updates, snapshots, renderer-function context owned by the application, and close.
- [x] The mounted runtime retains no view function and never invokes template code during actions, failed actions, snapshots, state inspection, or close.
- [x] Successful actions execute fixed callbacks and emit only `updateDataModel`; they never emit `UpdateComponents` or change callback registrations.
- [x] Snapshots contain fixed component definitions and current state without another tree walk, ID generation, callback extraction, or binding discovery.
- [x] Existing path-scoped updates, bound-path refreshes, key-removal behavior, no-op behavior, and rollback guarantees remain intact.
- [x] Conditional structure in core tests and examples is replaced with data-bound visibility, and dynamic collections use data-bound list templates.
- [x] Low-level standard `UpdateComponents` protocol and transport support remains intact; only high-level application emission is removed.
- [x] Close emits `deleteSurface` for the mount-selected surface, and a fresh mount performs one new materialization with its own supplied surface ID.
- [x] All existing native, browser, worker, and A2A call sites use the new API directly, with no compatibility aliases, deprecated start path, migration layer, feature flag, or parallel dynamic runtime.
- [x] Focused application and Todo tests prove one-shot evaluation, stable components and callbacks, mount-owned identity, and data-only actions through public APIs and standard A2UI messages.
