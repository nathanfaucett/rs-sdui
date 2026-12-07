import {
  type CatalogDefinition,
  defineCatalog,
} from "@sdui/a2ui-svelte/authoring";
import { APPLICATION_CATALOG_ID } from "./application-id.ts";
import { ContainerCatalog } from "./components/catalog.ts";

export const applicationDefinition: CatalogDefinition = defineCatalog({
  catalogId: APPLICATION_CATALOG_ID,
  title: "SDUI Application Components",
  description:
    "Components for building full application experiences with A2UI.",
  components: [ContainerCatalog],
});
