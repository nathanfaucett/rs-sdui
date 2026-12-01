# 01-storybook-controls-layout-theme.md

**Status:** ready-for-agent

**What to build:** Modify `scripts/generate-stories.ts` to generate proper controls from schemas instead of generic `object` controls for string, enum, number, and boolean types.

**Blocked by:** None

- [ ] Modify `scripts/generate-stories.ts` to generate proper controls from schemas
- [ ] Ensure controls match schema types (text, select, number, boolean)
- [ ] Update test expectations to reflect new control types

## User Stories

1. As a Storybook author, I want component controls to match their schema types so users see appropriate controls (text fields, selects, numbers) instead of raw JSON objects, so that properties can be edited intuitively.

## Implementation Decisions

- Modify `scripts/generate-stories.ts` to generate proper controls from schemas instead of generic `object` controls for string, enum, number, and boolean types.
- Keep existing test expectations for control types but update them to reflect the new schema-specific control generation.

## Testing Decisions

- Test control generation by examining generated `.stories.ts` files for proper control types (text, select, number, boolean) instead of generic object controls.

## Out of Scope

- Changing the A2UI wire protocol, its reserved Surface container, standard message shapes, or renderer expression semantics.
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
