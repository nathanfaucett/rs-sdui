import { type CatalogDefinition, defineCatalog } from "@sdui/a2ui-svelte/authoring";
import { Container } from "./components/container-schema.ts";

export const applicationDefinition: CatalogDefinition = defineCatalog({
  catalogId: "https://a2ui.org/specification/v1_0/catalogs/application/catalog.json",
  title: "SDUI Application Components",
  description: "Components for building full application experiences with A2UI.",
  components: [Container],
});
