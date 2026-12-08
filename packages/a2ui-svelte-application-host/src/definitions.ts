import {
  type CatalogDefinition,
  defineCatalog,
} from "@sdui/a2ui-svelte/authoring";
import { APPLICATION_HOST_CATALOG_ID } from "./application-host-id.js";
import { ApplicationHostCatalog } from "./application-host-catalog.js";

export const applicationHostDefinition: CatalogDefinition = defineCatalog({
  catalogId: APPLICATION_HOST_CATALOG_ID,
  title: "SDUI Application Host",
  description:
    "Places an independent canonical A2UI surface inside another surface.",
  components: [ApplicationHostCatalog],
});
