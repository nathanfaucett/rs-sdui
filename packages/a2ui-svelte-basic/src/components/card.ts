import { Child, type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.js";
import CardView from "./CardView.svelte";

export const cardSchema = z.object({
  child: Child.describe(
    "The ID of the single child component to be rendered inside the card. To display multiple elements, you MUST wrap them in a layout component (like Column or Row) and pass that container's ID here. Do NOT pass multiple IDs or a non-existent ID."
  ),
  weight: Weight.optional(),
});

export const Card: ComponentDefinition<typeof cardSchema, typeof CardView> = defineComponent({
  name: "Card",
  schema: cardSchema,
  view: CardView,
});
export { default as CardView } from "./CardView.svelte";
