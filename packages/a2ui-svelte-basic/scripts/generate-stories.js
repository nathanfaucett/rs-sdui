import { mkdir, readdir, readFile, rm, writeFile } from "node:fs/promises";
import {
  generateBasicStories,
  generateBasicStoryOrder,
} from "./generate-stories.js";

const check = process.argv.includes("--check");
const output = new URL("../stories/generated/", import.meta.url);
const stories = generateBasicStories();
const files = [
  ...stories,
  { fileName: "catalog-order.ts", source: generateBasicStoryOrder() },
];
const expectedNames = new Set(files.map((file) => file.fileName));
let existingNames = [];
try {
  existingNames = await readdir(output);
} catch {
  if (!check) await mkdir(output, { recursive: true });
}

const extraNames = existingNames.filter(
  (name) => name.endsWith(".stories.ts") && !expectedNames.has(name),
);
if (check) {
  const stale = [...extraNames];
  for (const file of files) {
    let current;
    try {
      current = await readFile(new URL(file.fileName, output), "utf8");
    } catch {
      current = "";
    }
    if (current !== file.source) stale.push(file.fileName);
  }
  if (stale.length > 0) {
    throw new Error(
      `Generated stories are stale; run generate:stories (${stale.sort().join(", ")})`,
    );
  }
} else {
  for (const file of files) {
    await writeFile(new URL(file.fileName, output), file.source, "utf8");
  }
  for (const name of extraNames) await rm(new URL(name, output));
}
