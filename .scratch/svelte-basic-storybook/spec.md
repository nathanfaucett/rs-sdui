# Spec: Schema-generated Storybook for the Basic Svelte Catalog

Date: 2026-11-29
Status: ready-for-agent

## Problem Statement

Maintainers cannot currently open one development tool and inspect all 18 Basic Catalog Svelte views. Hand-written stories would duplicate component property knowledge and drift from the Zod schemas. The stories must exercise the real A2UI runtime, including nested components, bindings, validation, and actions, without introducing Storybook-specific visual styles.

## Solution

Add a package-local Storybook using the Svelte/Vite framework. Generate deterministic TypeScript CSF stories from the Basic Catalog component definitions and their Zod schemas. Use small semantic example fixtures only where schemas cannot infer meaningful content. Render every story through the existing Basic Catalog, `MessageProcessor`, and `A2uiSurface` runtime path.

Generate a base story and enum-variant stories, with schema-derived Controls and descriptions. Use the existing package stylesheet without adding CSS, style blocks, wrapper classes, or a Storybook theme. Provide development and static-build commands and keep all Storybook code out of the published runtime package.

## User Stories

1. As a maintainer, I want to open Storybook and see every Basic Catalog Svelte view, so that I can inspect the complete catalog in one place.
2. As a maintainer, I want components listed in Basic Catalog order, so that Storybook matches the package documentation and runtime definition.
3. As a component developer, I want each component to have a generated base story, so that I do not need to write boilerplate for a new view.
4. As a component developer, I want every enum value to produce a story, so that supported variants remain visible.
5. As a component developer, I want enum variants generated one property at a time, so that Storybook does not contain an unmanageable Cartesian product of states.
6. As a component developer, I want schema defaults applied to generated examples, so that default values are not duplicated in story code.
7. As a component developer, I want useful generated stories after changing a Zod schema and rerunning the generator, so that schemas remain the source of truth.
8. As a reviewer, I want deterministic generated stories, so that repeated generation produces no unrelated changes.
9. As a reviewer, I want a stale-generation check, so that schema changes cannot land without corresponding story updates.
10. As a maintainer, I want invalid example fixtures to fail generation with the component and property involved, so that broken examples are corrected before Storybook starts.
11. As a maintainer, I want semantic example fixtures separate from catalog metadata, so that Storybook concerns cannot change the official Basic Catalog document.
12. As a Storybook user, I want enum Controls generated from schema values, so that only supported variants can be selected.
13. As a Storybook user, I want boolean, number, string, object, and array Controls to match schema property types, so that edits use the correct input mechanism.
14. As a Storybook user, I want available numeric bounds reflected in Controls, so that constrained values are easy to edit correctly.
15. As a Storybook user, I want schema descriptions shown with Controls, so that I can understand each property without reading the implementation.
16. As a Storybook user, I want object Controls for dynamic values and custom unions, so that I can edit bindings and structured values without an unsafe automatic conversion.
17. As a Storybook user, I want nested child components rendered through `A2uiSurface`, so that Button, Card, layouts, List, Tabs, and Modal show real behavior.
18. As a Storybook user, I want input stories backed by writable data bindings, so that editing a value exercises the official resolver and data model.
19. As a Storybook user, I want Button actions forwarded to Storybook, so that I can confirm event names and context without a backend.
20. As a Storybook user, I want validation examples for checkable components, so that disabled and error states are visible.
21. As a Storybook user, I want Tabs and Modal stories to support real interaction, so that selection, opening, closing, and focus behavior can be checked.
22. As a Storybook user, I want List template examples backed by a data model, so that generated children and relative bindings are demonstrated.
23. As a Storybook user, I want Image, Video, and AudioPlayer stories to use local media, so that stories do not require external network access.
24. As a Storybook user, I want components displayed with their existing package styles, so that Storybook does not invent a second visual design.
25. As a maintainer, I want no Storybook CSS, style blocks, custom theme, or story wrapper classes, so that visual behavior remains owned by the package.
26. As a component developer, I want Storybook to use source views and source styles, so that supported changes hot-reload without a package rebuild.
27. As a maintainer, I want processors disposed when stories change or unmount, so that old stories cannot retain resources or emit duplicate behavior.
28. As a maintainer, I want Storybook dependencies kept development-only, so that package consumers do not inherit them.
29. As a package consumer, I want runtime exports and catalog generation unchanged, so that adding Storybook has no migration cost.
30. As a package consumer, I want generated stories and static Storybook output excluded from the npm archive, so that published package contents remain focused.
31. As a reviewer, I want a production Storybook build, so that validation is not limited to the development server.
32. As a maintainer, I want documented generate, check, development, and build commands, so that the workflow is discoverable and repeatable.

## Implementation Decisions

- Add Storybook to the Basic Svelte package as development tooling. Use the Svelte/Vite framework and align Vite, Svelte plugin, and Tailwind versions with the existing browser example.
- Use standard TypeScript CSF for generated stories. Do not add the native Svelte CSF addon; the shared surface harness is the only new Svelte view required for Storybook.
- Make the story generator read `basicDefinition.components` directly. Zod schemas are the source for properties, defaults, required fields, enums, constraints, and descriptions. Do not reverse-engineer stories from Svelte implementations or the generated catalog JSON.
- Keep one semantic example fixture per component in generator-owned code. A fixture supplies meaningful values that schemas cannot infer, including labels, URLs, options, actions, child structure, bindings, and data models.
- Parse every fixture through its component Zod schema. Apply schema defaults through parsing and reject invalid fixtures before writing stories. Do not place Storybook metadata in Zod metadata or change catalog descriptions for Storybook.
- Generate a base story from each parsed fixture. Generate enum variants by changing one enum property at a time from that base. Permit explicit fixture-defined examples for bindings, validation, media, and other meaningful states that enum generation cannot represent.
- Treat the base story as the useful semantic example with schema defaults applied, not as an empty schema-only value. For example, a date/time fixture must enable a visible input mode.
- Generate sidebar entries in Basic Catalog order under a common Basic group. Generate story names deterministically from the base example, property names, and enum values.
- Pass generated component properties as top-level story args. Keep supporting components and other harness configuration separate and hide internal configuration from Controls where it is not useful to edit.
- Map enums to select Controls, booleans to boolean Controls, numbers to numeric Controls with available bounds, and strings to text Controls. Map arrays, objects, dynamic values, and custom unions to object Controls. Use Zod descriptions as Control documentation.
- Implement one shared surface harness that accepts the component name, root properties, optional supporting components, an optional data model, and an action callback.
- The harness creates a fresh `MessageProcessor` with `basicCatalog`, sends a standard `createSurface` message with the Basic catalog ID, obtains the surface, and renders it with `A2uiSurface`.
- The harness imports the source Basic runtime and views. Storybook does not import package build output for component rendering.
- On argument replacement, the harness creates a fresh processor and surface rather than mutating an old story in an undefined order. On replacement and unmount, it disposes the old processor exactly once. Normal user edits continue through the existing processor and writable bindings.
- Forward emitted A2UI actions unchanged to Storybook's action display. Do not execute backend behavior or invent action transformations.
- Generate supporting Text children for ordinary child references where sufficient. Use small fixture recipes for special structures such as modal triggers, tab panels, and mutually related options and bindings.
- Store generated stories in the development story tree and check them into Git, following the deterministic generated-catalog convention. Keep them outside the package source input so `svelte-package` does not publish them.
- Provide generation and stale-check commands. Development and static Storybook commands regenerate first; the package check command fails when generated stories are stale.
- Use the existing source stylesheet and existing Tailwind Vite processing. Add no CSS files, `<style>` blocks, Storybook theme, custom properties, utility-class wrappers, or component-style changes. Storybook's built-in layout parameters are allowed.
- Use small local media fixtures for media stories. Storybook must not require remote media or catalog endpoints.
- Ignore static Storybook output. Document the package-local commands in the Basic package documentation.
- Leave runtime exports, Zod definitions, catalog generation, package build inputs, and published entry points unchanged. Storybook integration must not add runtime dependencies or browser-side Zod authoring imports.

## Testing Decisions

- Use the generator module's public schema-to-story interface as the primary automated seam. Test external generation results, not private schema-walker functions or individual introspection branches.
- Follow the existing catalog generator and Node test-runner prior art. Compare deterministic generated artifacts, exercise stale checks, and assert useful failure messages.
- Verify that generation covers all 18 components in catalog order, applies Zod defaults, emits every enum variant without Cartesian expansion, produces the expected Control metadata, and validates every fixture.
- Verify that an intentionally invalid generator fixture fails with component and property context. Do not modify production schemas to create test cases.
- Keep existing Svelte view tests as the authority for detailed rendering behavior. Do not duplicate every view test in Storybook.
- Test the shared runtime harness externally through a production static Storybook build. Use browser automation to inspect sidebar coverage, rendered stories, Controls, actions, bindings, and lifecycle behavior rather than testing private harness state.
- Browser validation must confirm all 18 entries render without console errors, an enum Control changes the rendered variant, writable inputs update their data model, a Button emits one unchanged action per activation, Tabs switch panels, Modal opens and closes with focus return, and local media loads without remote requests.
- Browser validation must include argument replacement and repeated story navigation to detect stale surfaces, duplicate processors, and duplicate action emission.
- Run the existing Basic package check and test commands, story generation check, static Storybook build, package archive verification, and Biome checks sequentially. No new warnings are acceptable.
- Inspect the package archive to confirm that stories, generator code, local media fixtures, Storybook configuration, and static output are absent.
- Serve the static Storybook output for browser validation and stop the temporary server afterward. The development server alone is not sufficient validation.

## Out of Scope

- Hand-written story files for individual Basic components.
- Changes to Basic Svelte view implementations, public runtime exports, Zod schemas, or the official catalog document.
- New visual designs, custom Storybook styles, application theme demonstrations, dark-mode work, or design-token changes.
- Generating every possible combination of component properties.
- Backend transports, application servers, Rust changes, browser-example integration, or A2UI protocol changes.
- Publishing or hosting Storybook as a product feature.
- Chromatic, screenshot baselines, a new visual-regression service, or a new browser-test framework.
- Storybook Vitest integration or replacing the existing Node and Playwriter validation paths.
- Remote media dependencies, large media assets, or media transcoding.
- Automatic inference of meaningful labels, URLs, options, actions, or child content without semantic fixtures.
- New compatibility shims or parallel Storybook story formats.

## Further Notes

Semantic fixtures remain necessary because valid schema values are not necessarily useful visual examples. They are generator inputs, not hand-written stories: story variants, defaults, Controls, descriptions, and validation still come from the Zod schemas.

Generated stories are durable development artifacts and must be visible to Git. Static Storybook output and temporary validation evidence are generated artifacts and must not enter the durable issue tracker or npm archive.
