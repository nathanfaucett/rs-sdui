import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { textSchema } from "./text.schema.js";
import TextView from "./TextView.svelte";

export { textSchema } from "./text.schema.js";

export const Text: ComponentDefinition<typeof textSchema, typeof TextView> =
  defineComponent({
    name: "Text",
    schema: textSchema,
    view: TextView,
  });
export { default as TextView } from "./TextView.svelte";
