# `@sdui/a2ui-svelte-basic`

A2UI v1.0 Basic Catalog definitions and Svelte 5 views.

This stage provides `Text`, `Image`, `Icon`, `Video`, `AudioPlayer`, `Row`, `Column`, `List`, `Card`, and `Divider`. The root entry exports `basicCatalog`, `basicComponents`, and `CATALOG_ID` without importing Zod 4. Later tickets add the remaining Basic components and functions.

Use `@sdui/a2ui-svelte-basic/authoring` for the canonical Zod 4 definitions. Component subpaths such as `@sdui/a2ui-svelte-basic/text` export one definition, its schema, and its typed view. `catalog.json` is generated from those definitions and checked into Git.

The views use the official SDK resolver and `sanitizeMediaUrl`. Body Markdown is parsed without raw HTML, links, or images and sanitized before rendering. Custom icon data is assigned only to an SVG path `d` attribute. Layout and media variants use static Tailwind maps.

Import `@sdui/a2ui-svelte-basic/styles.css` once in the application. Provide the shadcn theme variables used by the compiled utilities and declare the `ui-sdk` layer before other application Tailwind imports.

```sh
pnpm --filter @sdui/a2ui-svelte-basic run check
pnpm --filter @sdui/a2ui-svelte-basic test
```
