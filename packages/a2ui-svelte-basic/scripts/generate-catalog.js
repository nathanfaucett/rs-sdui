import { readFile, writeFile } from "node:fs/promises";
import { stringifyCatalogJson } from "@sdui/a2ui-svelte/catalog-json";
import { basicDefinition } from "../src/authoring.ts";

const output = stringifyCatalogJson(basicDefinition);
const url = new URL("../catalog.json", import.meta.url);
if (process.argv.includes("--check")) {
  let current;
  try {
    current = await readFile(url, "utf8");
  } catch {
    current = "";
  }
  if (current !== output) throw new Error("catalog.json is stale; run generate:catalog");
} else {
  await writeFile(url, output, "utf8");
}
