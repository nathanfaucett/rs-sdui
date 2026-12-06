# 05: Migrate Basic input components to schema-only adapters

**What to build:** Complete the Basic component migration for Button, TextField, CheckBox, ChoicePicker, Slider, and DateTimeInput. Canonical schemas and catalog metadata become viewless, while existing public adapters retain their Svelte views and typed authoring contracts. After this slice, every Basic catalog component has a schema-only definition suitable for plain Node generation.

**Blocked by:** 04 — Migrate Basic layout components to schema-only adapters.

**Status:** ready-for-agent

- [ ] Each of the six input and action components has one canonical schema and metadata definition with no Svelte import.
- [ ] Each existing public component adapter preserves its component, schema, view, and auxiliary exports without duplicating metadata.
- [ ] Every component in the Basic catalog now comes from a viewless canonical definition.
- [ ] Generated catalog and Storybook outputs are byte-identical to their prior versions.
- [ ] Existing component subpaths and authoring exports retain their public behavior.
- [ ] Wire-property, resolved-view, writable-binding, validation, and component-property type tests remain valid.
- [ ] Input, action, validation, and rendering behavior remains unchanged.
- [ ] Published JavaScript and declarations contain no relative source `.ts` specifiers.
- [ ] Relevant Basic schema, catalog, Storybook, rendering, type, and package tests pass.
- [ ] No component implementation, generated document, dependency, or public export map changes.
