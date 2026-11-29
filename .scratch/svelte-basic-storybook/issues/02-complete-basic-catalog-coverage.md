# 02: Complete generated Basic Catalog coverage

**What to build:** A maintainer can inspect and interact with generated stories for all 18 Basic Catalog components. The first ticket's generator and runtime harness now cover every component, meaningful semantic fixture, local media asset, validation state, and supported enum variant without custom styles.

**Blocked by:** 01: Trace schema-generated stories through Storybook

**Status:** ready-for-agent

- [ ] All 18 components have generated stories in Basic Catalog order, with useful base examples and every enum variant represented without Cartesian expansion.
- [ ] Semantic fixtures for the remaining components pass their Zod schemas and supply meaningful labels, values, options, actions, child structures, bindings, and data models without changing catalog metadata.
- [ ] Generic supporting children and small fixture recipes render Card, layouts, List templates, Tabs, Modal, and other nested structures through the same shared runtime harness.
- [ ] ChoicePicker, Slider, DateTimeInput, CheckBox, and the other input examples demonstrate their documented writable values and relevant validation states.
- [ ] Generated Controls cover all schema property types, with object controls for dynamic values and custom unions and internal harness configuration hidden where appropriate.
- [ ] Image, Video, and AudioPlayer use small local media fixtures and require no remote media or catalog requests.
- [ ] The complete story set still contains no Storybook CSS, style blocks, custom theme, custom properties, utility-class wrappers, or component-style changes.
- [ ] Package documentation explains generation, stale checking, development, and static-build commands; the package check detects stale generated stories.
- [ ] Production browser validation covers all 18 entries, console errors, enum Controls, input bindings, single action emission, Tabs, Modal focus return, local media, argument replacement, and repeated story navigation.
- [ ] Existing Basic package checks and tests, generator checks, static Storybook build, package archive verification, and Biome checks pass sequentially without new warnings.
- [ ] The npm archive excludes stories, generator code, media fixtures, Storybook configuration, and static output, and no runtime dependency or browser-side Zod authoring import is added.
