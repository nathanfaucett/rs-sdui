import { mkdir, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { generateBasicStories } from "./generate-stories.ts";

const check = process.argv.includes("--check");
const output = new URL("../stories/generated/", import.meta.url);
const stories = generateBasicStories();
const expectedNames = new Set(stories.map((story) => story.fileName));
let existingNames = [];
try {
  existingNames = await readdir(output);
} catch {
  if (!check) await mkdir(output, { recursive: true });
}

const extraNames = existingNames.filter(
  (name) => name.endsWith(".stories.ts") && !expectedNames.has(name)
);
if (check) {
  const stale = [...extraNames];
  for (const story of stories) {
    let current;
    try {
      current = await readFile(new URL(story.fileName, output), "utf8");
    } catch {
      current = "";
    }
    if (current !== story.source) stale.push(story.fileName);
  }
  if (stale.length > 0) {
    throw new Error(
      `Generated stories are stale; run generate:stories (${stale.sort().join(", ")})`
    );
  }
} else {
  for (const story of stories) {
    await writeFile(new URL(story.fileName, output), story.source, "utf8");
  }
  for (const name of extraNames) await rm(new URL(name, output));
}
