import { ChildList, type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.js";
import ColumnView from "./ColumnView.svelte";

export const columnSchema = z
  .object({
    children: ChildList.describe(
      "Defines the children. Use an array of strings for a fixed set of children, or a template object to generate children from a data list. Children cannot be defined inline, they must be referred to by ID."
    ),
    justify: z
      .enum(["start", "center", "end", "spaceBetween", "spaceAround", "spaceEvenly", "stretch"])
      .default("start")
      .describe(
        "Defines the arrangement of children along the main axis (vertically). Use 'spaceBetween' to push items to the edges (e.g. header at top, footer at bottom), or 'start'/'end'/'center' to pack them together."
      ),
    align: z
      .enum(["center", "end", "start", "stretch"])
      .default("stretch")
      .describe(
        "Defines the alignment of children along the cross axis (horizontally). This is similar to the CSS 'align-items' property."
      ),
    weight: Weight.optional(),
  })
  .describe(
    "A layout component that arranges its children vertically. To create a grid layout, nest Rows within this Column."
  );

export const Column: ComponentDefinition<typeof columnSchema, typeof ColumnView> = defineComponent({
  name: "Column",
  schema: columnSchema,
  view: ColumnView,
});
export { default as ColumnView } from "./ColumnView.svelte";
