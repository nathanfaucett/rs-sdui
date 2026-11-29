# 05: Implement input and selection components

**What to build:** Add `TextField`, `CheckBox`, `ChoicePicker`, `Slider`, and `DateTimeInput` with typed two-way renderer-local bindings, validation, and UI SDK controls.

**Blocked by:** 02: Build the Svelte surface renderer

**Status:** ready-for-agent

- [x] `TextField` implements short, long, number, and obscured variants with the correct UI SDK parts.
- [x] `CheckBox` reads and writes booleans without truthiness bugs.
- [x] `ChoicePicker` implements exclusive and multiple selection, checkbox and chip displays, and case-insensitive filtering.
- [x] Exclusive choices use zero- or one-item arrays on the wire; multiple choices preserve string arrays.
- [x] `Slider` implements min, max, steps, decimal values, and numeric writes.
- [x] `DateTimeInput` implements every date/time enable combination, bounds, and ISO 8601 conversion.
- [x] Controls remain controlled by resolved props and read-only literals do not receive fake setters.
- [x] Input setters update local data without sending actions; related bound views update immediately.
- [x] Validation errors, `aria-invalid`, labels, descriptions, focus, and keyboard behavior pass tests.
- [x] Emitted definitions for these components deep-equal the official Basic JSON sections.

## Comments

- Completed and validated on `feature/a2ui-svelte`; integrated by merge commit `ac54e9f`.
