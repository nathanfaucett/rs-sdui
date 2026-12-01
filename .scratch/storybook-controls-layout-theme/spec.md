# Spec: Storybook Controls, Layout, and Theming [L1-138]

## Problem Statement [L6-14]

Application authors can currently view and edit component properties in Storybook, but the generated controls expose raw JSON objects instead of user-friendly controls for common property types. Media components (Image, Video, AudioPlayer) render at 0×0 size in the centered preview, making them appear empty. The preview environment lacks global dark theme application, preventing dark mode preview.

## Solution [L14-26]

Make Storybook controls user-friendly by generating component-specific controls from schemas, fix layout issues by providing explicit width/height constraints in media components and using fullscreen layout for complex fixtures, and add global dark theme support to the preview environment.

## User Stories [L26-63]

1. As a Storybook author, I want component controls to match their schema types so users see appropriate controls (text fields, selects, numbers) instead of raw JSON objects, so that properties can be edited intuitively.

2. As a Storybook author, I want media components to render at proper sizes in the preview so that empty 0×0 components are eliminated and visual fidelity is maintained.

3. As a Storybook author, I want the preview environment to support dark mode through a global theme toggle so that dark mode is consistently applied across all stories.

4. As a Storybook author, I want complex fixtures like Tabs and Modals to use fullscreen layout so that their content is visible and interactions are clearly demonstrated.

5. As a Storybook author, I want control editing to reflect actual component behavior so that validation rules and data bindings are properly represented in the UI.

## Implementation Decisions [L63-94]

- Modify `scripts/generate-stories.ts` to generate proper controls from schemas instead of generic `object` controls for string, enum, number, and boolean types.

- Add explicit width/height constraints to ImageView component and use `object-fit` classes to ensure proper sizing in centered preview.

- Modify `.storybook/preview.ts` to add a theme toggle that applies `.dark` class to the document root and applies CSS variables for background/foreground.

- Update `SurfaceHarness.svelte` to use `layout: "fullscreen"` for complex fixtures like Tabs, Modals, and Row/Column to ensure full visibility.

- Keep existing test expectations for control types but update them to reflect the new schema-specific control generation.

- Keep all existing test expectations intact except for control type assertions that must now reflect schema-specific control types.

## Testing Decisions [L94-117]

- Use the public Storybook API as the primary test seam: verify control types, layout behavior, and theme application through public interactions.

- Test control generation by examining generated `.stories.ts` files for proper control types (text, select, number, boolean) instead of generic object controls.

- Verify layout behavior by checking that complex fixtures use `layout: "fullscreen"` and that media components render with proper dimensions.

- Verify theme application by checking that `.dark` class is applied to document root and CSS variables are properly set.

- Verify that invalid templates fail mount before surface emission and that valid templates succeed.

- Verify that repeated mounts produce identical component IDs and action source IDs.

- Verify that snapshots contain fixed component definitions and current state without additional template evaluations.

- Verify that actions emit only `updateDataModel` messages and never `UpdateComponents`.

## Out of Scope [L117-131]

- Changing the A2UI wire protocol, its reserved Surface container, standard message shapes, or renderer expression semantics.

- Allowing application authors to select surface IDs, component IDs, or the reserved A2UI component entry ID.

- Random UUID v7 generation, a new UUID dependency, or globally unique component IDs across independent surfaces.

- A new component-key authoring system where no key already exists. Child indices are sufficient for those relations.

- Multiple surfaces owned by one application instance. Separate mounted applications retain separate identities and state.

- Dynamic application-driven component updates, component deletion messages, or structural view diffing.

- Removing standard `UpdateComponents` support from low-level protocol, transport, recovery, or renderer code that must remain A2UI-compatible.

- Proving arbitrary Rust builder code or callbacks pure. The enforced boundary is one-shot template evaluation and immutable mounted component definitions.

## Further Notes [L131-138]

The existing Todo application is the behavioral reference for this model. Its current tests already demonstrate that complete user interactions require no component updates. The work primarily makes that guarantee structural and moves identity and materialization to mount.

Static component definitions do not mean a static-looking interface. Text, values, validation, formatting, visibility, list membership, and other renderer-evaluated data can continue to change through standard A2UI bindings and functions.

Stable generated source component IDs are part of the action contract. Deterministic key/index-based IDs are preferred over random UUIDs because they support reproducible messages, action dispatch, snapshots, recovery, and later interface authoring without additional identity mapping.
