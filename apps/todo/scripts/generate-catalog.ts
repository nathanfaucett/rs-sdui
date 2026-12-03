import { readFile } from "node:fs/promises";
import { stringifyCatalogJson, writeCatalogJson } from "@sdui/a2ui-svelte/catalog-json";
import { todoCatalog } from "../catalog.ts";

const output = new URL("../catalog.json", import.meta.url);

if (process.argv.includes("--check")) {
  const current = await readFile(output, "utf8");
  const expected = stringifyCatalogJson(todoCatalog);
  if (current !== expected) {
    console.error(
      "apps/todo/catalog.json is stale. Run pnpm --filter @sdui/todo run generate:catalog."
    );
    process.exitCode = 1;
  }
} else {
  await writeCatalogJson(output, todoCatalog);
}
