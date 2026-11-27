import { type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { iconSchema } from "../schemas.js";
import IconView from "./IconView.svelte";

export const Icon: ComponentDefinition<typeof iconSchema, typeof IconView> = defineComponent({
  name: "Icon",
  schema: iconSchema,
  view: IconView,
});
export { iconNames, iconSchema } from "../schemas.js";
export { default as IconView } from "./IconView.svelte";
