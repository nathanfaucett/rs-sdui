import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { applicationHostSchema } from "./application-host.schema.ts";
import ApplicationHostView from "./ApplicationHostView.svelte";

export { applicationHostSchema } from "./application-host.schema.js";

export const ApplicationHost: ComponentDefinition<
  typeof applicationHostSchema,
  typeof ApplicationHostView
> = defineComponent({
  name: "ApplicationHost",
  schema: applicationHostSchema,
  view: ApplicationHostView,
});
