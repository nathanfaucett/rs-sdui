import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const root = new URL("../", import.meta.url);
const forbidden = [
  /["']zod(?:\/|["'])/,
  /node:fs/,
  /authoring/,
  /catalog-json/,
  /setSignalImplementation/,
  /\.\/emit\.js/,
  /\.\/annotations\.js/,
  /\.\/catalog-definition\.js/,
];

async function dependencyClosure(entry) {
  const visited = new Set();
  async function visit(url) {
    if (visited.has(url.href)) return;
    visited.add(url.href);
    const source = await readFile(url, "utf8");
    for (const pattern of forbidden) assert.doesNotMatch(source, pattern, url.pathname);
    const imports = source.matchAll(/(?:from|import)\s*(?:\(\s*)?["'](\.[^"']+)["']/g);
    for (const match of imports) await visit(new URL(match[1], url));
  }
  await visit(entry);
  return visited;
}

test("root and runtime entries exclude Zod 4, Node, and authoring modules", async () => {
  const rootClosure = await dependencyClosure(new URL("dist/index.js", root));
  const runtimeClosure = await dependencyClosure(new URL("dist/runtime-catalog.js", root));
  assert.ok(rootClosure.has(new URL("dist/runtime-properties.js", root).href));
  assert.ok(rootClosure.has(new URL("dist/A2uiSurface.svelte", root).href));
  assert.ok(rootClosure.has(new URL("dist/A2uiNode.svelte", root).href));
  assert.ok(rootClosure.has(new URL("dist/signal-value.js", root).href));
  assert.ok(runtimeClosure.size >= 1);

  const manifest = JSON.parse(await readFile(new URL("package.json", root), "utf8"));
  assert.equal(manifest.devDependencies.zod, "4.6.7");
  assert.deepEqual(Object.keys(manifest.exports), [
    ".",
    "./authoring",
    "./runtime-catalog",
    "./catalog-json",
    "./application-host.json",
  ]);
});

test("project-owned source contains no Zod 3 authoring import", async () => {
  const source = await readFile(new URL("dist/authoring.js", root), "utf8");
  const wire = await readFile(new URL("dist/wire.js", root), "utf8");
  assert.match(source, /from "\.\/wire\.js"/);
  assert.match(wire, /from "zod"/);
  assert.doesNotMatch(wire, /zod\/v3|zod3/);
});
