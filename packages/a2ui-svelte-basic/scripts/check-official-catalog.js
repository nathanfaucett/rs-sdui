import assert from "node:assert/strict";
import { CATALOG_ID } from "../src/catalog-id.js";
import { createBasicCatalogDocument } from "./basic-catalog-document.js";

const response = await fetch(CATALOG_ID, {
  signal: AbortSignal.timeout(30_000),
});
if (!response.ok)
  throw new Error(`Official catalog request failed: HTTP ${response.status}`);

assert.deepEqual(createBasicCatalogDocument(), await response.json());
console.log(`Generated catalog structurally matches ${CATALOG_ID}`);
