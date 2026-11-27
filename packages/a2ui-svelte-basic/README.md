# `@sdui/a2ui-svelte-basic`

Shared package scaffold for the A2UI v1.0 Basic Catalog and its Svelte 5 views.

The root entry exports `CATALOG_ID` only at this intermediate stage. Tickets 03–05 add component definitions and views. Ticket 06 completes the `basicCatalog` and `basicComponents` runtime exports and publication conformance. The manifest already declares every component subpath so component work does not require root aggregator edits.

Use `@sdui/a2ui-svelte-basic/authoring` for shared Zod 4 catalog definitions. Component subpaths export their canonical definitions and views as they are implemented.

Import `@sdui/a2ui-svelte-basic/styles.css` once in the application. Provide the shadcn theme variables used by the compiled utilities and declare the `ui-sdk` layer before other application Tailwind imports.

```sh
pnpm --filter @sdui/a2ui-svelte-basic run check
pnpm --filter @sdui/a2ui-svelte-basic test
```
