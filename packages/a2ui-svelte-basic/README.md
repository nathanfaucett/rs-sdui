# `@sdui/a2ui-svelte-basic`

The complete A2UI v1.0 Basic Catalog with Svelte 5 views.

The package includes all 18 components in official order: `Text`, `Image`, `Icon`, `Video`, `AudioPlayer`, `Row`, `Column`, `List`, `Card`, `Tabs`, `Modal`, `Divider`, `Button`, `TextField`, `CheckBox`, `ChoicePicker`, `Slider`, and `DateTimeInput`.

All 14 declared Basic functions use the official SDK implementations: `required`, `regex`, `length`, `numeric`, `email`, `formatString`, `formatNumber`, `formatCurrency`, `formatDate`, `pluralize`, `openUrl`, `and`, `or`, and `not`. The `@index` system function remains SDK-owned and is not added to the catalog document.

## Runtime

The root entry exports `basicCatalog`, `basicComponents`, and `CATALOG_ID`. It loads the generated JSON through the official `Catalog.fromJson()` API, attaches the Svelte views and official function executables, and preserves the document through `toJson()`. The root browser entry excludes Zod 4, catalog authoring code, Node-only generators, and official Lit view implementations.

Register `basicCatalog` with the application-owned `MessageProcessor`. Use component subpaths such as `@sdui/a2ui-svelte-basic/text` to derive a smaller or extended catalog without importing every view.

Import the compiled utilities once in the application:

```ts
import "@sdui/a2ui-svelte-basic/styles.css";
```

Consumers do not need to scan `node_modules` for Tailwind classes. Provide the shadcn theme variables used by the compiled utilities and declare the `ui-sdk` cascade layer before other application Tailwind imports.

## Authoring and generation

Use `@sdui/a2ui-svelte-basic/authoring` for the canonical Zod 4 component definitions. The generation-only catalog template uses official `basicCatalog.toJson()` metadata and function declarations. These imports stay outside the browser root entry.

`catalog.json` is generated from the Zod 4 component definitions and official Basic document template, checked into Git, and included in the package. Do not edit it manually. It deep-equals the official Basic fixture, including component and function order, descriptions, references, mixins, definitions, and function metadata.

```sh
pnpm --filter @sdui/a2ui-svelte-basic run generate:catalog
pnpm --filter @sdui/a2ui-svelte-basic run check:catalog
```

Rust `sdui-codegen` can consume this checked-in file directly. Cargo does not need to invoke pnpm.

Application-owned catalogs follow the same pattern with `@sdui/a2ui-svelte/authoring`, `@sdui/a2ui-svelte/catalog-json`, and `@sdui/a2ui-svelte/runtime-catalog`. A custom catalog can declare its own Zod 4 schemas, functions, and Svelte views. Mixed surfaces select implementations by catalog and implementation identity, so duplicate component names do not collide.

## Package contents

The npm archive contains `catalog.json`, compiled `styles.css`, declarations, Svelte sources, component subpath exports, and this README. Tests, fixtures, and Node-only scripts are excluded. `prepack` builds the package and verifies these contents and entry-point boundaries.

The views use the official SDK resolver and `sanitizeMediaUrl`. Body Markdown is parsed without raw HTML, links, or images and sanitized before rendering. Custom icon data is assigned only to an SVG path `d` attribute. All component variants use static Tailwind class maps.
