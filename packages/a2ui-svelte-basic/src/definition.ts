import { defineCatalog } from "@sdui/a2ui-svelte/authoring";
import { CATALOG_ID } from "./catalog-id.js";
import { Weight } from "./schemas.js";

export { CATALOG_ID };

export const basicDefinition = defineCatalog({
  catalogId: CATALOG_ID,
  title: "A2UI Basic Catalog",
  description: "Unified catalog of basic A2UI components and functions.",
  components: [],
  definitions: [Weight],
});
