import { defineCatalogComponent } from "@sdui/a2ui-core/authoring";
import { applicationHostSchema } from "./application-host.schema.js";

export const ApplicationHostCatalog = defineCatalogComponent(
  "ApplicationHost",
  applicationHostSchema,
);
