import { readFile, writeFile } from "node:fs/promises";
import { emitCatalogJson } from "@sdui/a2ui-svelte/catalog-json";
import { applicationDefinition } from "../src/application-definition.ts";

const output = `${JSON.stringify(emitCatalogJson(applicationDefinition), null, 2)}\n`;
const url = new URL("../application.json", import.meta.url);
if (process.argv.includes("--check")) {
  let current;
  try {
    current = await readFile(url, "utf8");
  } catch {
    current = "";
  }
  if (current !== output) {
    throw new Error("application.json is stale; run generate:application");
  }
} else {
  await writeFile(url, output, "utf8");
}
