import {
  type CatalogDefinition,
  DynamicBoolean,
  DynamicString,
  defineCatalog,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import ApplicationHostView from "./ApplicationHostView.svelte";
import { APPLICATION_HOST_CATALOG_ID } from "./application-host-id.js";

const ApplicationHost = defineComponent({
  name: "ApplicationHost",
  schema: z.object({
    targetSurfaceId: DynamicString.describe("The canonical surface ID rendered inside this host."),
    application: DynamicString.optional().describe(
      "The application key resolved by the selected remote backend."
    ),
    backend: DynamicString.optional().describe("The registered remote transport backend key."),
    session: DynamicString.optional().describe("The remote transport session identity."),
    online: DynamicBoolean.optional().describe("Whether the remote connection should be online."),
    statusId: DynamicString.optional().describe(
      "The application-instance identity included in declared status arguments."
    ),
    statusCall: z
      .object({
        "@call": z.string(),
        catalogId: z.string().optional(),
        args: z.record(z.string(), z.unknown()).optional(),
      })
      .strict()
      .optional()
      .describe("An agent function call that receives observed remote status."),
  }),
  view: ApplicationHostView,
});

export const applicationHostDefinition: CatalogDefinition = defineCatalog({
  catalogId: APPLICATION_HOST_CATALOG_ID,
  title: "SDUI Application Host",
  description: "Places an independent canonical A2UI surface inside another surface.",
  components: [ApplicationHost],
});
