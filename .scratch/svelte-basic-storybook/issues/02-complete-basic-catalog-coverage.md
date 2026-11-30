# 02: Complete generated Basic Catalog coverage

**What to build:** A maintainer can inspect and interact with generated stories for all 18 Basic Catalog components. The first ticket's generator and runtime harness now cover every component, meaningful semantic fixture, local media asset, validation state, and supported enum variant without custom styles.

**Blocked by:** 01: Trace schema-generated stories through Storybook

**Status:** done

- [x] All 18 components have generated stories in Basic Catalog order, with useful base examples and every enum variant represented without Cartesian expansion.
- [x] Semantic fixtures for the remaining components pass their Zod schemas and supply meaningful labels, values, options, actions, child structures, bindings, and data models without changing catalog metadata.
- [x] Generic supporting children and small fixture recipes render Card, layouts, List templates, Tabs, Modal, and other nested structures through the same shared runtime harness.
- [x] ChoicePicker, Slider, DateTimeInput, CheckBox, and the other input examples demonstrate their documented writable values and relevant validation states.
- [x] Generated Controls cover all schema property types, with object controls for dynamic values and custom unions and internal harness configuration hidden where appropriate.
- [x] Image, Video, and AudioPlayer use small local media fixtures and require no remote media or catalog requests.
- [x] The complete story set still contains no Storybook CSS, style blocks, custom theme, custom properties, utility-class wrappers, or component-style changes.
- [x] Package documentation explains generation, stale checking, development, and static-build commands; the package check detects stale generated stories.
- [x] Production browser validation covers all 18 entries, console errors, enum Controls, input bindings, single action emission, Tabs, Modal focus return, local media, argument replacement, and repeated story navigation.
- [x] Existing Basic package checks and tests, generator checks, static Storybook build, package archive verification, and Biome checks pass sequentially without new warnings.
- [x] The npm archive excludes stories, generator code, media fixtures, Storybook configuration, and static output, and no runtime dependency or browser-side Zod authoring import is added.

## Comments

- 2026-11-30 integration review: `build:storybook` succeeds but retains two upstream tooling warnings. Node prints `[DEP0205] DeprecationWarning: \`module.register()\` is deprecated. Use \`module.registerHooks()\` instead.` Vite also reports a chunk larger than 500 kB: `assets/storybook-core-*.js` is 840.33 kB (236.34 kB gzip). This is Storybook 10.6.9's self-contained `storybook/dist/preview/runtime.js` minified chunk (about 840 kB; the runtime alone is about 832 kB). Local Rolldown grouping cannot split its internals, and `interactions: false` does not remove it. No supported local split exists. The chunk limit was not raised, and no suppression or compatibility transform was added. The build is not warning-free; this is the residual upstream tooling exception.
