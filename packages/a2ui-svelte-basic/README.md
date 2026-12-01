# `@sdui/a2ui-svelte-basic`

The complete A2UI v1.0 Basic Catalog with Svelte 5 views.

The package includes all 18 components in official order: `Text`, `Image`, `Icon`, `Video`, `AudioPlayer`, `Row`, `Column`, `List`, `Card`, `Tabs`, `Modal`, `Divider`, `Button`, `TextField`, `CheckBox`, `ChoicePicker`, `Slider`, and `DateTimeInput`.

All 14 declared Basic functions use the official SDK implementations: `required`, `regex`, `length`, `numeric`, `email`, `formatString`, `formatNumber`, `formatCurrency`, `formatDate`, `pluralize`, `openUrl`, `and`, `or`, and `not`. The `@index` system function remains SDK-owned and is not added to the catalog document.

## Installation

```sh
pnpm add @sdui/a2ui-svelte-basic @sdui/a2ui-svelte @a2ui/web_core svelte
```

Install Zod 4 only when authoring or generating catalogs:

```sh
pnpm add -D zod@4.6.7
```

The browser root entry does not require Zod 4.

## External publication

**Release blocker:** External publication requires an official `@a2ui/web_core` release with period-separated component-ID grammar: nonempty UAX #31 or ASCII-digit segments. The workspace patch does not flow to published consumers. Clean package publication against unpatched `0.16.1` is unsupported.

## Cascade layer and theme

Import the compiled utilities once. Declare the `ui-sdk` cascade layer before Tailwind. The package includes the default shadcn neutral theme, semantic Tailwind tokens, light/dark colors, and the standard radius scale. It also maps those tokens to the UI SDK component variables:

```css
@layer ui-sdk;
@import "@sdui/a2ui-svelte-basic/styles.css";
@import "tailwindcss";
```

No application theme CSS is required. Add the `dark` class to the document root to use the default dark theme. Applications can override the semantic shadcn variables when needed. Consumers do not need to scan `node_modules` for Tailwind classes.

## Runtime and ownership

The root entry exports `basicCatalog`, `basicComponents`, and `CATALOG_ID`. It loads the generated JSON through official `Catalog.fromJson()`, attaches the Svelte views and official function executables, and preserves the document through `toJson()`. The root browser entry excludes Zod 4, catalog authoring code, Node-only generators, and official Lit view implementations.

Register `basicCatalog` with the application-owned `MessageProcessor` before connecting transport. Use component subpaths such as `@sdui/a2ui-svelte-basic/text` to derive a smaller or extended catalog without importing every view.

## Reusable controls

`@sdui/a2ui-svelte-basic/controls` exports `BasicButton`, `TextFieldView`, and `ChoicePickerView` for application-owned Svelte shells. `BasicButton` and `ButtonView` share the same UI SDK button primitive. The controls entry contains no Zod 4 or catalog authoring code.

| Owner | Responsibility |
| --- | --- |
| Basic package | Zod 4 Basic definitions, 18 Svelte views, generated `catalog.json`, compiled styles, and official function registration |
| `@sdui/a2ui-svelte` | Generic authoring, emission, runtime loading, surface rendering, and resolver lifecycle |
| `@a2ui/web_core` | Official protocol processing, bindings, checks, and Basic function behavior |
| Application | Theme values, processor and catalog registration, transport, persistence, and reconnects |
| Rust application | Standard A2UI messages and typed builders generated from the checked-in catalog |

For a full reconnect, preserve stale UI while offline, then dispose the old renderer and processor. Create a fresh processor and renderer before applying `Application::snapshot()`. Register `basicCatalog` again on that processor. Never apply a full snapshot to the old processor and never blindly replay outbound actions.

## Authoring and generation

Use `@sdui/a2ui-svelte-basic/authoring` for the canonical Zod 4 component definitions. The generation-only catalog template uses official `basicCatalog.toJson()` metadata and function declarations. These imports stay outside the browser root entry.

`catalog.json` is generated from the Zod 4 component definitions and official Basic document template, checked into Git, and included in the package. Do not edit it manually. It structurally matches the official Basic document, including descriptions, references, mixins, definitions, and function metadata. Object-key order does not affect this comparison.

```sh
pnpm --filter @sdui/a2ui-svelte-basic run generate:catalog
pnpm --filter @sdui/a2ui-svelte-basic run check:catalog
pnpm --filter @sdui/a2ui-svelte-basic run check:catalog:official
pnpm --filter @sdui/a2ui-svelte-basic run build
pnpm --filter @sdui/a2ui-svelte-basic run prepack
```

`generate:catalog` writes the document. `check:catalog` regenerates in memory and fails on a difference. `check:catalog:official` requires network access and compares the generated document with the official URL using structural JSON equality. It is not part of the offline build. `build` generates, compiles declarations and Svelte sources, compiles styles, and checks the catalog. `prepack` also verifies package contents and entry-point boundaries.

Rust `sdui-codegen` consumes the checked-in file directly. Cargo does not invoke pnpm. `apps/browser-example/rust/BASIC-NOTICE` retains the official upstream commit and Apache License 2.0 attribution.

## Storybook

The development Storybook covers all 18 components in Basic Catalog order with standard TypeScript CSF generated from the Basic Zod schemas and semantic fixtures. It includes every enum variant, nested children and templates, writable inputs, validation states, and interactive Tabs and Modal recipes. Image, Video, and AudioPlayer use small local media assets; Storybook does not require remote media or catalog requests. Stories use the source runtime, views, and stylesheet. Development and static builds regenerate the stories first. The package check fails when the committed generated files are stale.

```sh
pnpm --filter @sdui/a2ui-svelte-basic run generate:stories
pnpm --filter @sdui/a2ui-svelte-basic run check:stories
pnpm --filter @sdui/a2ui-svelte-basic run storybook
pnpm --filter @sdui/a2ui-svelte-basic run build:storybook
```

`storybook` serves the development UI on port 6006. `build:storybook` writes the ignored `storybook-static` directory. Storybook dependencies, configuration, stories, and output are development-only and are excluded from the npm archive.

## Custom catalogs and runtime JSON

Application-owned catalogs follow the same pattern with `@sdui/a2ui-svelte/authoring`, `@sdui/a2ui-svelte/catalog-json`, and `@sdui/a2ui-svelte/runtime-catalog`. A custom catalog can declare its own Zod 4 schemas, functions, and Svelte views. Mixed surfaces select implementations by catalog and implementation identity, so duplicate component names do not collide.

Keep Zod 4 definitions in Node-only authoring modules. Browser code imports the generated JSON and a runtime-only object containing views and executable functions. `createRuntimeCatalog()` performs the official `Catalog.fromJson()` load and preserves the source document. See `@sdui/a2ui-svelte/README.md` for a complete custom example.

## Package contents

The npm archive contains `catalog.json`, compiled `styles.css`, declarations, Svelte sources, component subpath exports, and this README. The compiled CSS is generated from `src/styles.css` by `build` and `prepack`; it is not checked into Git. Consumers import it through the same `@sdui/a2ui-svelte-basic/styles.css` package export. Tests, fixtures, and Node-only scripts are excluded. `prepack` builds the package and verifies these contents and entry-point boundaries.

The views use the official SDK resolver and `sanitizeMediaUrl`. Body Markdown is parsed without raw HTML, links, or images and sanitized before rendering. Custom icon data is assigned only to an SVG path `d` attribute. All component variants use static Tailwind class maps.
