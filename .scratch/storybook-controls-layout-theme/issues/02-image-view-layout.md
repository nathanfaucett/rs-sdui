# 02-image-view-layout.md

**Status:** ready-for-agent

**What to build:** Add explicit width/height constraints to ImageView component and use object-fit classes to ensure proper sizing in centered preview.

**Blocked by:** None

- [ ] Add explicit width/height constraints to ImageView component
- [ ] Add object-fit classes to ensure proper sizing
- [ ] Verify media components render at proper sizes in preview

## User Stories

1. As a Storybook author, I want media components to render at proper sizes in the preview so that empty 0×0 components are eliminated and visual fidelity is maintained.

## Implementation Decisions

- Add explicit width/height constraints to ImageView component and use object-fit classes to ensure proper sizing in centered preview.

## Testing Decisions

- Verify layout behavior by checking that media components render with proper dimensions.

## Out of Scope

- Changing the A2UI wire protocol, its reserved Surface container, standard message shapes, or renderer expression semantics.
- Compatibility shims, deprecated APIs, legacy modules, migrations, feature flags, protocol versions, or parallel static and dynamic application runtimes.
