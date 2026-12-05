import { z } from "zod";
import ApplicationHostView from "./ApplicationHostView.svelte";
import { APPLICATION_HOST_CATALOG_ID } from "./application-host-id.js";
import {
  type CatalogDefinition,
  DynamicString,
  defineCatalog,
  defineComponent,
} from "./authoring.js";

const ApplicationHost = defineComponent({
  name: "ApplicationHost",
  schema: z.object({
    targetSurfaceId: DynamicString.describe(
      "The globally unique canonical surface ID rendered inside this host."
    ),
  }),
  view: ApplicationHostView,
});

export const applicationHostDefinition: CatalogDefinition = defineCatalog({
  catalogId: APPLICATION_HOST_CATALOG_ID,
  title: "SDUI Application Host",
  description: "Places an independent canonical A2UI surface inside another surface.",
  components: [ApplicationHost],
});
