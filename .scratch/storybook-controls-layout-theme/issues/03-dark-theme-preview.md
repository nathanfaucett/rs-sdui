# 03-dark-theme-preview.md

**Status:** ready-for-agent

**What to build:** Add global dark theme support to the preview environment through a theme toggle that applies `.dark` class to the document root and applies CSS variables for background/foreground.

**Blocked by:** None

- [ ] Modify `.storybook/preview.ts` to add a theme toggle
- [ ] Apply `.dark` class to the document root for dark mode
- [ ] Apply CSS variables for background/foreground in dark mode

## User Stories

1. As a Storybook author, I want the preview environment to support dark mode through a global theme toggle so that dark mode is consistently applied across all stories.

## Implementation Decisions

- Modify `.storybook/preview.ts` to add a theme toggle that applies `.dark` class to the document root and applies CSS variables for background/foreground.

## Testing Decisions

- Verify theme application by checking that `.dark` class is applied to document root and CSS variables are properly set.

## Out of Scope

- Changing the A2UI wire protocol, its reserved Surface container, standard message shapes, or renderer expression semantics.
- Compatibility shims, deprecated APIs, legacy modules, migrations, feature flags, protocol versions, or parallel static and dynamic application runtimes.
