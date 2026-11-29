import { ChildList, type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.js";
import RowView from "./RowView.svelte";

export const rowSchema = z
  .object({
    children: ChildList.describe(
      "Defines the children. Use an array of strings for a fixed set of children, or a template object to generate children from a data list. Children cannot be defined inline, they must be referred to by ID."
    ),
    justify: z
      .enum(["center", "end", "spaceAround", "spaceBetween", "spaceEvenly", "start", "stretch"])
      .default("start")
      .describe(
        "Defines the arrangement of children along the main axis (horizontally). Use 'spaceBetween' to push items to the edges, or 'start'/'end'/'center' to pack them together."
      ),
    align: z
      .enum(["start", "center", "end", "stretch"])
      .default("stretch")
      .describe(
        "Defines the alignment of children along the cross axis (vertically). This is similar to the CSS 'align-items' property, but uses camelCase values (e.g., 'start')."
      ),
    weight: Weight.optional(),
  })
  .describe(
    "A layout component that arranges its children horizontally. To create a grid layout, nest Columns within this Row."
  );

export const Row: ComponentDefinition<typeof rowSchema, typeof RowView> = defineComponent({
  name: "Row",
  schema: rowSchema,
  view: RowView,
});
export { default as RowView } from "./RowView.svelte";
