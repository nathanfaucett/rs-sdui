import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { dividerSchema } from "./divider.schema.js";
import DividerView from "./DividerView.svelte";

export { dividerSchema } from "./divider.schema.js";

export const Divider: ComponentDefinition<
  typeof dividerSchema,
  typeof DividerView
> = defineComponent({
  name: "Divider",
  schema: dividerSchema,
  view: DividerView,
});
export { default as DividerView } from "./DividerView.svelte";
