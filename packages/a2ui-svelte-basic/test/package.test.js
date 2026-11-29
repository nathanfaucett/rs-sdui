import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { mkdtemp, readdir, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

const execFileAsync = promisify(execFile);
const root = new URL("../", import.meta.url);
const components = [
  ["text", "TextView"],
  ["image", "ImageView"],
  ["icon", "IconView"],
  ["video", "VideoView"],
  ["audio-player", "AudioPlayerView"],
  ["row", "RowView"],
  ["column", "ColumnView"],
  ["list", "ListView"],
  ["card", "CardView"],
  ["tabs", "TabsView"],
  ["modal", "ModalView"],
  ["divider", "DividerView"],
  ["button", "ButtonView"],
  ["text-field", "TextFieldView"],
  ["check-box", "CheckBoxView"],
  ["choice-picker", "ChoicePickerView"],
  ["slider", "SliderView"],
  ["date-time-input", "DateTimeInputView"],
];
const forbiddenRuntime = [
  /["']zod(?:\/|["'])/,
  /node:/,
  /authoring/,
  /catalog-json/,
  /@a2ui\/lit/,
  /\/catalogs\/basic\/v1\/components\//,
  /\bA2ui(?:Text|Button|Card|CheckBox)\b/,
];

function withoutTypeImports(source) {
  return source.replace(/import\s+type[\s\S]*?from\s*["'][^"']+["'];?/g, "");
}

async function dependencyClosure(entry) {
  const visited = new Set();
  async function visit(url) {
    if (visited.has(url.href)) return;
    visited.add(url.href);
    const source = withoutTypeImports(await readFile(url, "utf8"));
    for (const pattern of forbiddenRuntime) assert.doesNotMatch(source, pattern, url.pathname);
    const imports = source.matchAll(/(?:from|import)\s*(?:\(\s*)?["'](\.[^"']+)["']/g);
    for (const match of imports) await visit(new URL(match[1], url));
  }
  await visit(entry);
  return visited;
}

test("the manifest publishes every component and the prepack contract", async () => {
  const manifest = JSON.parse(await readFile(new URL("package.json", root), "utf8"));
  assert.deepEqual(manifest.files, ["dist", "catalog.json", "styles.css", "README.md"]);
  assert.equal(manifest.scripts.prepack, "pnpm run build && node scripts/verify-package.js");
  assert.equal(manifest.exports["./catalog.json"], "./catalog.json");
  assert.equal(manifest.exports["./styles.css"], "./styles.css");
  assert.equal(manifest.exports["./controls"].import, "./dist/controls.js");
  for (const [name] of components) {
    assert.equal(manifest.exports[`./${name}`].types, `./dist/components/${name}.d.ts`);
    assert.equal(manifest.exports[`./${name}`].import, `./dist/components/${name}.js`);
  }

  for (const [name, view] of components) {
    for (const extension of ["js", "d.ts"]) {
      await readFile(new URL(`dist/components/${name}.${extension}`, root), "utf8");
    }
    await readFile(new URL(`dist/components/${view}.svelte`, root), "utf8");
  }
});

test("the controls browser entry excludes authoring and Zod 4", async () => {
  const closure = await dependencyClosure(new URL("dist/controls.js", root));
  assert.ok(closure.has(new URL("dist/components/BasicButton.svelte", root).href));
  assert.ok(closure.has(new URL("dist/components/TextFieldView.svelte", root).href));
  assert.ok(closure.has(new URL("dist/components/ChoicePickerView.svelte", root).href));
});

test("the root browser entry excludes authoring, Zod 4, Node, and official Lit views", async () => {
  const closure = await dependencyClosure(new URL("dist/index.js", root));
  assert.ok(closure.has(new URL("dist/runtime.js", root).href));
  assert.ok(closure.has(new URL("dist/official-functions.js", root).href));
  for (const [, view] of components) {
    assert.ok(closure.has(new URL(`dist/components/${view}.svelte`, root).href));
  }

  const source = await readFile(new URL("src/styles.css", root), "utf8");
  assert.match(source, /@source "\.\/\*\*\/\*\.\{ts,svelte\}";/);
  assert.doesNotMatch(source, /@source[^;]*node_modules/);
});

test("pnpm pack contains only publication artifacts", async () => {
  const directory = await mkdtemp(join(tmpdir(), "a2ui-svelte-basic-pack-"));
  try {
    await execFileAsync("pnpm", ["pack", "--ignore-scripts", "--pack-destination", directory], {
      cwd: fileURLToPath(root),
      timeout: 120000,
    });
    const archive = (await readdir(directory)).find((name) => name.endsWith(".tgz"));
    assert.ok(archive, "pnpm pack did not produce an archive");
    const { stdout } = await execFileAsync("tar", ["-tf", join(directory, archive)]);
    const files = new Set(stdout.trim().split("\n"));
    for (const required of [
      "package/README.md",
      "package/catalog.json",
      "package/styles.css",
      "package/dist/index.js",
      "package/dist/index.d.ts",
      "package/dist/authoring.js",
      "package/dist/components/TextView.svelte",
      "package/dist/components/DateTimeInputView.svelte",
      "package/dist/components/text.d.ts",
      "package/dist/components/date-time-input.d.ts",
    ]) {
      assert.ok(files.has(required), `${required} is missing from the archive`);
    }
    for (const path of files) {
      assert.doesNotMatch(path, /\/(?:test|fixtures|scripts|stories|node_modules)\//, path);
      assert.doesNotMatch(path, /storybook/i, path);
    }
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});
