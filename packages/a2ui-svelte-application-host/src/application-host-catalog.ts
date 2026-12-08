import { defineCatalogComponent } from "@sdui/a2ui-svelte/authoring";
import { applicationHostSchema } from "./application-host.schema.js";

export const ApplicationHostCatalog = defineCatalogComponent(
  "ApplicationHost",
  applicationHostSchema,
);
