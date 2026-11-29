import { type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { dividerSchema } from "../schemas.js";
import DividerView from "./DividerView.svelte";

export const Divider: ComponentDefinition<typeof dividerSchema, typeof DividerView> =
  defineComponent({
    name: "Divider",
    schema: dividerSchema,
    view: DividerView,
  });
export { dividerSchema } from "../schemas.js";
export { default as DividerView } from "./DividerView.svelte";
