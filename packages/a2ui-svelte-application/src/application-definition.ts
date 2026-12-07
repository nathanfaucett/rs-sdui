import { type CatalogDefinition, defineCatalog } from "@sdui/a2ui-svelte/authoring";
import { APPLICATION_CATALOG_ID } from "./application-id.js";
import { Container } from "./components/container.js";

export const applicationDefinition: CatalogDefinition = defineCatalog({
  catalogId: APPLICATION_CATALOG_ID,
  title: "SDUI Application Components",
  description: "Components for building full application experiences with A2UI.",
  components: [Container],
});
