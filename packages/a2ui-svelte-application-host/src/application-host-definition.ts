import type { CatalogComponent, CatalogDefinition } from "@sdui/a2ui-svelte/authoring";
import ApplicationHostView from "./ApplicationHostView.svelte";
import { applicationHostDefinition as schemaDefinition } from "./application-host-schema.ts";

const ApplicationHost = schemaDefinition.components[0] as (typeof schemaDefinition.components)[0];

const applicationHostComponent: CatalogComponent = {
  name: ApplicationHost.name,
  schema: ApplicationHost.schema,
  view: ApplicationHostView,
};

export const applicationHostDefinition: CatalogDefinition = {
  catalogId: schemaDefinition.catalogId,
  title: schemaDefinition.title ?? "",
  description: schemaDefinition.description ?? "",
  components: [applicationHostComponent],
  functions: schemaDefinition.functions ?? [],
  definitions: schemaDefinition.definitions ?? [],
  ...(schemaDefinition.instructions !== undefined
    ? { instructions: schemaDefinition.instructions }
    : {}),
};
