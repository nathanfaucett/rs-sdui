import { defineCatalogComponent } from "@sdui/a2ui-svelte/authoring";
import { containerSchema } from "./container.schema.js";

export const ContainerCatalog = defineCatalogComponent(
  "Container",
  containerSchema,
);
