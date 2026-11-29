# 04: Implement actions, tabs, and modal

**What to build:** Add `Button`, `Tabs`, and `Modal` with UI SDK behavior, complete schema definitions, resolved children, local UI state, validation, and accessible interaction.

**Blocked by:** 02: Build the Svelte surface renderer

**Status:** ready-for-agent

- [x] `Button` implements all variants, arbitrary catalog children, checks, disabled state, and direct action invocation.
- [x] Button action promises are handled without losing user activation or creating duplicate dispatches.
- [x] `Tabs` supports dynamic titles and children, keyboard navigation, selection clamping, and local selected-index state.
- [x] `Modal` uses its trigger and content children, supports focus management and closing, and preserves the correct node state.
- [x] A changed `node.id` remounts local state; ordinary property updates preserve it.
- [x] Shared accessibility attributes override inferred names and descriptions correctly.
- [x] Component tests cover mouse and keyboard operation, checks, dynamic children, shrinking tabs, and cleanup.
- [x] Emitted definitions for these components deep-equal the official Basic JSON sections.

## Comments

- Completed and validated on `feature/a2ui-svelte`; integrated by merge commit `ac54e9f`.
