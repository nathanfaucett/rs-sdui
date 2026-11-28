import { type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { textSchema } from "../schemas.js";
import TextView from "./TextView.svelte";

export const Text: ComponentDefinition<typeof textSchema, typeof TextView> = defineComponent({
  name: "Text",
  schema: textSchema,
  view: TextView,
});
export { textSchema } from "../schemas.js";
export { default as TextView } from "./TextView.svelte";
