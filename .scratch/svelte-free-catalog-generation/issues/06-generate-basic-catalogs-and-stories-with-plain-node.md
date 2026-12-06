# 06: Generate Basic catalogs and stories with plain Node

**What to build:** Remove the final server-generation Svelte loader. Basic catalog generation, catalog freshness checks, Storybook generation and checks, and official-catalog comparison all run under plain Node from the schema-only authoring graph. The committed documents and stories remain byte-identical, and the published package retains its existing runtime and public exports.

**Blocked by:** 05 — Migrate Basic input components to schema-only adapters.

**Status:** ready-for-agent

- [ ] Basic catalog generation and freshness checks run with plain Node and no custom loader registration.
- [ ] Basic Storybook generation and freshness checks run with plain Node and no custom loader registration.
- [ ] Official Basic catalog comparison runs with plain Node when network access is available.
- [ ] The Basic server-generation loader is deleted; Storybook, Vite, and test-only Svelte loading remain unchanged.
- [ ] All generation works before package compilation from a clean build state without stale build output.
- [ ] The generated catalog, generated stories, and component order are byte-identical to their prior versions.
- [ ] No generation command loads a Svelte component, rune module, or `svelte/compiler`.
- [ ] Published JavaScript and declarations contain no relative source `.ts` specifiers.
- [ ] Basic authoring and generation documentation describes the schema-only graph and Svelte adapter boundary.
- [ ] Basic package checks, tests, builds, and package-artifact verification pass sequentially with no new warnings.
- [ ] No new dependency, replacement loader, public export, runtime catalog interface, or generated protocol content is introduced.
