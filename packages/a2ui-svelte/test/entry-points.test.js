import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const root = new URL("../", import.meta.url);
const forbidden = [
  /["']zod(?:\/|["'])/,
  /node:fs/,
  /\.\/annotations\.js/,
  /\.\/catalog-definition\.js/,
  /\.\/emit\.js/,
  /\.\/wire\.js/,
];

async function dependencyClosure(entry) {
  const visited = new Set();
  async function visit(url) {
    if (visited.has(url.href)) return;
    visited.add(url.href);
    const source = await readFile(url, "utf8");
    for (const pattern of forbidden)
      assert.doesNotMatch(source, pattern, url.pathname);
    const imports = source.matchAll(
      /(?:from|import)\s*(?:\(\s*)?["'](\.[^"']+)["']/g,
    );
    for (const match of imports) await visit(new URL(match[1], url));
  }
  await visit(entry);
  return visited;
}

test("root and runtime entries exclude Zod 4, Node, and internal authoring modules", async () => {
  const rootClosure = await dependencyClosure(new URL("dist/index.js", root));
  const runtimeClosure = await dependencyClosure(
    new URL("dist/runtime-catalog.js", root),
  );
  assert.ok(rootClosure.has(new URL("dist/A2uiSurface.svelte", root).href));
  assert.ok(rootClosure.has(new URL("dist/A2uiNode.svelte", root).href));
  assert.ok(rootClosure.has(new URL("dist/signal-value.js", root).href));
  assert.ok(runtimeClosure.size >= 1);

  const manifest = JSON.parse(
    await readFile(new URL("package.json", root), "utf8"),
  );
  // zod no longer in devDependencies (only in tests via peer)
  assert.ok(!manifest.devDependencies?.zod);
  assert.deepEqual(Object.keys(manifest.exports).sort(), [
    ".",
    "./authoring",
    "./catalog-json",
    "./runtime-catalog",
  ]);
});

test("authoring facade re-exports from core, no Svelte in authoring entry", async () => {
  const source = await readFile(new URL("dist/authoring.js", root), "utf8");
  assert.match(source, /from "@sdui\/a2ui-core\/authoring"/);
  assert.doesNotMatch(source, /["']svelte(?:\/|["'])/);
});
