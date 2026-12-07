import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { iconSchema } from "./icon.schema.js";
import IconView from "./IconView.svelte";

export { iconNames, iconSchema } from "./icon.schema.js";

export const Icon: ComponentDefinition<typeof iconSchema, typeof IconView> =
  defineComponent({
    name: "Icon",
    schema: iconSchema,
    view: IconView,
  });
export { default as IconView } from "./IconView.svelte";
