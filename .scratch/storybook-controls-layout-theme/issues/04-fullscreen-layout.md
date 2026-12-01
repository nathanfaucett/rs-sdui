# 04-fullscreen-layout.md

**Status:** closed

**What to build:** Update SurfaceHarness.svelte to use layout: "fullscreen" for complex fixtures like Tabs, Modals, and Row/Column to ensure full visibility.

**Blocked by:** None

- [x] Update SurfaceHarness.svelte to use layout: "fullscreen" for complex fixtures
- [x] Ensure Tabs and Modals use fullscreen layout
- [x] Ensure Row and Column use fullscreen layout

## User Stories

1. As a Storybook author, I want complex fixtures like Tabs and Modals to use fullscreen layout so that their content is visible and interactions are clearly demonstrated.

## Implementation Decisions

- Update SurfaceHarness.svelte to use layout: "fullscreen" for complex fixtures like Tabs, Modals, and Row/Column to ensure full visibility.

## Testing Decisions

- Verify layout behavior by checking that complex fixtures use layout: "fullscreen".

## Out of Scope

- Changing the A2UI wire protocol, its reserved Surface container, standard message shapes, or renderer expression semantics.
- Compatibility shims, deprecated APIs, legacy modules, migrations, feature flags, protocol versions, or parallel static and dynamic application runtimes.

## Comments

- Implemented through generated Storybook parameters in `scripts/generate-stories.ts`. `SurfaceHarness.svelte` does not own Storybook layout metadata.
