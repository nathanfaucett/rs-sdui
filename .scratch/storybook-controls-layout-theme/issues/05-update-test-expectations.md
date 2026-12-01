# 05-update-test-expectations.md

**Status:** ready-for-agent

**What to build:** Update test expectations for control types and layout in generated stories to reflect the new schema-specific control generation.

**Blocked by:** 01: Modify generate-stories.ts to generate proper controls from schemas

- [ ] Update test expectations for control types in generated stories
- [ ] Update test expectations for layout behavior in generated stories
- [ ] Verify tests pass with new control types

## User Stories

1. As a Storybook author, I want control editing to reflect actual component behavior so that validation rules and data bindings are properly represented in the UI.

## Implementation Decisions

- Keep existing test expectations for control types but update them to reflect the new schema-specific control generation.
- Keep all existing test expectations intact except for control type assertions that must now reflect schema-specific control types.

## Testing Decisions

- Test control generation by examining generated `.stories.ts` files for proper control types (text, select, number, boolean) instead of generic object controls.

## Out of Scope

- Changing the A2UI wire protocol, its reserved Surface container, standard message shapes, or renderer expression semantics.
- Compatibility shims, deprecated APIs, legacy modules, migrations, feature flags, protocol versions, or parallel static and dynamic application runtimes.
