import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const root = new URL("../", import.meta.url);
const forbidden = [
  /["']svelte(?:\/|["'])/,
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

test("root and runtime entries exclude Svelte, Zod 4, Node, and internal authoring modules", async () => {
  const rootClosure = await dependencyClosure(new URL("dist/index.js", root));
  const runtimeClosure = await dependencyClosure(
    new URL("dist/runtime-catalog.js", root),
  );
  assert.ok(rootClosure.has(new URL("dist/runtime-properties.js", root).href));
  assert.ok(runtimeClosure.size >= 1);

  const manifest = JSON.parse(
    await readFile(new URL("package.json", root), "utf8"),
  );
  assert.equal(manifest.devDependencies.zod, "4.6.7");
  assert.deepEqual(Object.keys(manifest.exports).sort(), [
    ".",
    "./authoring",
    "./catalog-json",
    "./properties",
    "./runtime-catalog",
    "./runtime-properties",
  ]);
});

test("authoring entry contains Zod 4 and wire, no Svelte", async () => {
  const source = await readFile(new URL("dist/authoring.js", root), "utf8");
  const wire = await readFile(new URL("dist/wire.js", root), "utf8");
  assert.match(source, /from "\.\/wire\.js"/);
  assert.match(wire, /from "zod"/);
  assert.doesNotMatch(wire, /zod\/v3|zod3/);
  assert.doesNotMatch(source, /["']svelte(?:\/|["'])/);
});

test("catalog-json entry contains Node fs", async () => {
  const source = await readFile(new URL("dist/catalog-json.js", root), "utf8");
  assert.match(source, /node:fs/);
});
