import { readFile, writeFile } from "node:fs/promises";
import { emitCatalogJson } from "@sdui/a2ui-svelte/catalog-json";
import { applicationHostDefinition } from "../src/application-host-definition.ts";

const output = `${JSON.stringify(emitCatalogJson(applicationHostDefinition), null, 2)}\n`;
const url = new URL("../application-host.json", import.meta.url);
if (process.argv.includes("--check")) {
  let current;
  try {
    current = await readFile(url, "utf8");
  } catch {
    current = "";
  }
  if (current !== output) {
    throw new Error("application-host.json is stale; run generate:application-host");
  }
} else {
  await writeFile(url, output, "utf8");
}
