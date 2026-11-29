import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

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
const manifest = JSON.parse(await readFile(new URL("package.json", root), "utf8"));
assert.deepEqual(manifest.files, ["dist", "catalog.json", "styles.css", "README.md"]);

const required = [
  "catalog.json",
  "styles.css",
  "dist/index.js",
  "dist/index.d.ts",
  "dist/authoring.js",
  "dist/authoring.d.ts",
  "dist/controls.js",
  "dist/controls.d.ts",
];
for (const [name, view] of components) {
  assert.ok(manifest.exports[`./${name}`], `Missing component export: ${name}`);
  required.push(
    `dist/components/${name}.js`,
    `dist/components/${name}.d.ts`,
    `dist/components/${view}.svelte`
  );
}
for (const path of required) await readFile(new URL(path, root), "utf8");

for (const path of ["dist/index.js", "dist/runtime.js", "dist/official-functions.js"]) {
  const source = await readFile(new URL(path, root), "utf8");
  assert.doesNotMatch(source, /["']zod(?:\/|["'])/, path);
  assert.doesNotMatch(source, /authoring|catalog-json|node:|@a2ui\/lit/, path);
  assert.doesNotMatch(source, /\/catalogs\/basic\/v1\/components\//, path);
}
