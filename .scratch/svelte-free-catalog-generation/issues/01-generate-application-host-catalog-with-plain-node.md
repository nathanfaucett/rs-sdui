# 01: Generate the Application Host catalog with plain Node

**What to build:** Establish the schema-only catalog pattern through one complete package slice. Application Host catalog generation and freshness checks run under plain Node without compiling Svelte or using a custom loader. The generic catalog component type no longer requires a view, while view-bearing component definitions remain supported. TypeScript source imports use native Node loading during generation and emitted `.js` specifiers in package artifacts.

**Blocked by:** None (can start immediately).

**Status:** ready-for-agent

- [ ] The generic catalog component type contains only schema and catalog metadata; existing view-bearing definitions remain valid catalog inputs.
- [ ] The Application Host authoring graph imports no Svelte components or rune modules.
- [ ] Application Host generation and freshness-check scripts run with plain Node and contain no custom loader registration.
- [ ] The Application Host server-generation loader is deleted; test-only Svelte loading remains unchanged.
- [ ] Generation still runs before package compilation and does not depend on existing build output.
- [ ] The generated Application Host document is byte-identical to its prior version.
- [ ] Published Application Host JavaScript and declarations contain no relative source `.ts` specifiers.
- [ ] Existing Application Host validation, rendering, recovery, and remote-application tests pass without behavior changes.
- [ ] Shared authoring documentation explains the schema-only generation seam and Svelte adapter role.
- [ ] No dependency or runtime catalog interface is added or changed.
