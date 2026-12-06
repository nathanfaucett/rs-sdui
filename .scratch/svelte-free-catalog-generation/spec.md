# Spec: Svelte-free catalog generation

Date: 2026-12-06
Status: ready-for-agent

## Problem Statement

Catalog and Storybook generation currently requires a custom Node loader in the Basic, Application, and Application Host packages. The loader compiles Svelte components even though generation only reads Zod schemas and catalog metadata.

The same loader also maps source `.js` imports to `.ts` files. Therefore, removing only Svelte compilation would not allow plain Node execution.

This coupling gives Node-only tools an unnecessary dependency on `svelte/compiler`. It also mixes two separate concerns: catalog authoring and Svelte view assembly.

## Solution

Make catalog definitions schema-only. Keep Svelte views in adapter modules that compose those definitions with their views.

Catalog generation, catalog checks, official-catalog comparison, and Storybook generation must run with plain Node. They must not load Svelte components or use a custom loader.

Existing public component exports and runtime view attachment must keep their current behavior. Generated catalog documents must remain unchanged.

Use TypeScript's source-import extension support for the schema-only module graph. Package builds must emit normal `.js` specifiers.

## User Stories

1. As a catalog maintainer, I want to generate catalogs with plain Node, so that generation does not require Svelte compilation.
2. As a catalog maintainer, I want Node to load only schemas and catalog metadata, so that the generation dependency graph matches its actual needs.
3. As a catalog maintainer, I want one canonical definition for each component, so that schema metadata is not duplicated between Node and Svelte modules.
4. As a Basic package maintainer, I want catalog generation without a custom loader, so that the standard document remains easy to reproduce.
5. As a Basic package maintainer, I want Storybook generation without a custom loader, so that story generation uses the same schema-only graph.
6. As a Basic package maintainer, I want official-catalog comparison without a custom loader, so that this check has the same module requirements as local generation.
7. As an Application package maintainer, I want application catalog generation without Svelte imports, so that its single schema does not require a server-rendering hook.
8. As an Application Host maintainer, I want host catalog generation without Svelte imports, so that infrastructure schemas remain independent of remote-rendering views.
9. As a component author, I want existing named component, schema, and view exports preserved, so that this refactor does not unnecessarily change consumer imports.
10. As a component author, I want component subpaths to keep their current view exports, so that extended catalogs can still import individual Svelte implementations.
11. As a runtime maintainer, I want runtime catalog assembly left unchanged, so that view attachment and function execution retain their tested behavior.
12. As a browser maintainer, I want generated JSON and browser runtime behavior unchanged, so that the refactor cannot alter protocol documents or rendering.
13. As a package consumer, I want published JavaScript and declarations to contain resolvable `.js` imports, so that source-only `.ts` specifiers do not leak into package artifacts.
14. As a maintainer, I want generation to work before package compilation, so that a clean checkout does not depend on stale `dist` output.
15. As a reviewer, I want the package scripts themselves to prove that no loader is required, so that future Svelte imports in the schema graph fail immediately.
16. As a reviewer, I want existing catalog and runtime tests reused, so that the refactor is checked through public behavior rather than internal module structure.
17. As a maintainer, I want test-only Svelte loaders retained, so that browser-like rendering tests continue to work.
18. As a maintainer, I want no new dependencies, so that the refactor reduces tooling rather than replacing it with another loader.
19. As a documentation reader, I want the authoring and generation boundary described clearly, so that future schemas do not reintroduce view imports.
20. As a reviewer, I want byte-identical generated documents, so that any schema or metadata regression is visible immediately.

## Implementation Decisions

### 1. Schema-only catalog definitions

- Treat the catalog component definition as a schema and metadata concept. It contains the component name, Zod schema, parent and child constraints, and metadata.
- Remove the view requirement from the generic catalog component type. JSON emission does not use views.
- Retain the view-bearing component definition for Svelte adapter modules and existing public component exports.
- Do not add a second catalog-definition model or a compatibility layer.

### 2. Canonical definitions and Svelte adapters

- Move each Basic component's schema and viewless catalog definition into a schema-only authoring module.
- Keep the existing public component module as the Svelte adapter. It composes the canonical viewless definition with its Svelte view.
- Preserve existing component, schema, and view export names.
- Use the same separation for the Application Container component.
- Make the Application Host catalog definition schema-only. Its runtime already imports the host view directly.
- The catalog-level definitions import only schema-only component definitions.
- Do not duplicate names, schemas, constraints, or metadata between the canonical definitions and adapters.

### 3. Runtime boundary

- Keep runtime catalog creation unchanged. It continues to load generated JSON and attach Svelte views by component name.
- Do not import Zod authoring modules from browser root entries.
- Do not change official Basic function registration or remote application behavior.
- Do not change Svelte component implementations.

### 4. Plain Node source loading

- Remove all three server-side Svelte registration hooks.
- Remove their `--import` arguments from generation and check scripts.
- Keep generation before package compilation.
- Use explicit `.ts` relative imports throughout each schema-only source graph.
- Enable TypeScript import-extension rewriting for the affected packages. Published JavaScript and declarations must use `.js` relative specifiers.
- Scope configuration changes to the packages that need them. Do not rewrite unrelated source imports.
- Do not replace the removed hooks with another custom resolver or a new runtime dependency.

### 5. Public and generated contracts

- Preserve package export maps and public entry-point names.
- Preserve generated catalog contents and formatting.
- Keep internal schema-only modules out of new public subpath exports unless an existing export requires them.
- Update authoring and generation documentation to distinguish schema-only definitions from Svelte adapters.
- Replace the superseded module arrangement directly. Do not retain parallel definitions.

## Testing Decisions

### Primary seam: package generation commands

Use the existing generation and check commands as the main test seam. These commands exercise the highest relevant public behavior:

- Basic catalog generation and freshness checking.
- Basic Storybook generation and freshness checking.
- Official Basic catalog comparison when network access is available.
- Application catalog generation and freshness checking.
- Application Host catalog generation and freshness checking.

Run them without custom Node import hooks. A Svelte import anywhere in the schema-only graph will then fail naturally.

Run generation before compilation from a clean build state. This proves that generation does not depend on existing `dist` files.

### Existing behavioral tests

Reuse the current test suites:

- Basic catalog tests must continue to match the official document and committed JSON.
- Application Host tests must continue to validate and emit the same host document.
- Storybook tests must continue to generate the same stories and component order.
- Runtime tests must continue to render views and execute functions.
- Package tests must continue to verify public entry points and package contents.

Tests must compare external documents, generated files, package artifacts, and rendered behavior. They must not assert the new internal file layout.

### Package artifact checks

Extend existing package-artifact checks where necessary:

- Published relative imports must not retain source `.ts` specifiers.
- Existing component subpaths must still expose their schemas, definitions, and views.
- Browser root entries must still exclude Zod authoring code and Node-only modules.
- Generated catalogs must be byte-identical to their pre-refactor versions.

Run the relevant package checks and builds sequentially from the repository root. No Rust validation is required if the generated catalogs remain unchanged.

## Out of Scope

- Changing A2UI protocol messages or catalog JSON.
- Changing component schemas, metadata, styling, or rendering.
- Redesigning runtime catalog creation.
- Adding a new authoring package.
- Replacing Svelte loaders used by tests, Storybook, or Vite.
- Changing supported Node versions.
- Converting unrelated TypeScript imports across the workspace.
- Adding compatibility shims or parallel catalog-definition APIs.

## Further Notes

The runtime already demonstrates the correct seam: schemas produce documents, while runtime assembly attaches views. This spec extends that separation into the authoring graph.

A successful implementation deletes tooling and preserves behavior. Any generated document difference requires investigation rather than regeneration and acceptance.

The main implementation risk is incorrect `.ts` specifier rewriting in published artifacts. Package-artifact checks must cover it.
