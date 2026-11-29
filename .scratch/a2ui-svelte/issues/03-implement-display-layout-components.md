# 03: Implement display and layout components

**What to build:** Add the Basic display, media, and layout definitions and views: `Text`, `Image`, `Icon`, `Video`, `AudioPlayer`, `Row`, `Column`, `List`, `Card`, and `Divider`.

**Blocked by:** 02: Build the Svelte surface renderer

**Status:** ready-for-agent

- [x] Every component has one code-owned schema and a view typed from that schema.
- [x] `Text` supports safe simple Markdown, both variants, inherited colors, and stale-render protection.
- [x] `Image`, `Video`, and `AudioPlayer` implement every property and sanitize all media URLs.
- [x] `Icon` covers every declared icon name and custom path data without raw SVG injection.
- [x] `Row`, `Column`, and `List` implement all alignment, direction, weight, static-child, and template-child behavior.
- [x] `Card` renders one child and `Divider` renders both axes with accessible semantics.
- [x] Static Tailwind maps cover every variant and compiled package CSS contains all used utilities.
- [x] Shared accessibility, hidden state, missing children, and progressive updates work for every component.
- [x] Component and accessibility tests cover all properties, dynamic updates, media security, and keyboard-relevant behavior.
- [x] Emitted definitions for these components deep-equal the official Basic JSON sections.

## Comments

- Completed and validated on `feature/a2ui-svelte`; integrated by merge commit `ac54e9f`.
