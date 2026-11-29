import {
  type ComponentDefinition,
  DynamicString,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.js";
import TextView from "./TextView.svelte";

export const textSchema = z.object({
  text: DynamicString.describe(
    "The text content to display. While simple Markdown formatting is supported (i.e. without HTML, images, or links), utilizing dedicated UI components is generally preferred for a richer and more structured presentation."
  ),
  variant: z.enum(["caption", "body"]).default("body").describe("A hint for the base text style."),
  weight: Weight.optional(),
});

export const Text: ComponentDefinition<typeof textSchema, typeof TextView> = defineComponent({
  name: "Text",
  schema: textSchema,
  view: TextView,
});
export { default as TextView } from "./TextView.svelte";
