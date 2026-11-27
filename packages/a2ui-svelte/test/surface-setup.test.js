import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const root = new URL("../", import.meta.url);

test("owns each resolver in a surface-keyed component setup", async () => {
  const surface = await readFile(new URL("src/A2uiSurface.svelte", root), "utf8");
  const owned = await readFile(new URL("src/A2uiResolvedSurface.svelte", root), "utf8");

  assert.doesNotMatch(surface, /NodeResolver/);
  assert.match(surface, /#key surface/);
  assert.match(owned, /const resolver = new NodeResolver\(surface\)/);
  assert.match(owned, /onDestroy\(\(\) => resolver.dispose\(\)\)/);
  assert.doesNotMatch(owned, /\$derived[\s\S]*new NodeResolver/);
});
