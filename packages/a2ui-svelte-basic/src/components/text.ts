import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import TextView from "./TextView.svelte";
import { Text as SchemaText, textSchema } from "./text-schema.ts";

export { textSchema };

export const Text: ComponentDefinition<typeof textSchema, typeof TextView> = {
  ...SchemaText,
  view: TextView,
};
export { default as TextView } from "./TextView.svelte";
