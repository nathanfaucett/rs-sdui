import { writeFile } from "node:fs/promises";
import type { CatalogDefinition } from "./catalog-definition.js";
import { stringifyCatalogJson } from "./emit.js";

export { emitCatalogJson, stringifyCatalogJson } from "./emit.js";

export async function writeCatalogJson(
  path: string | URL,
  definition: CatalogDefinition,
): Promise<void> {
  await writeFile(path, stringifyCatalogJson(definition), "utf8");
}
