import { ChildList, type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.js";
import ListView from "./ListView.svelte";

export const listSchema = z.object({
  children: ChildList.describe(
    "Defines the children. Use an array of strings for a fixed set of children, or a template object to generate children from a data list."
  ),
  direction: z
    .enum(["vertical", "horizontal"])
    .default("vertical")
    .describe("The direction in which the list items are laid out."),
  align: z
    .enum(["start", "center", "end", "stretch"])
    .default("stretch")
    .describe("Defines the alignment of children along the cross axis."),
  weight: Weight.optional(),
});

export const List: ComponentDefinition<typeof listSchema, typeof ListView> = defineComponent({
  name: "List",
  schema: listSchema,
  view: ListView,
});
export { default as ListView } from "./ListView.svelte";
