import { type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { cardSchema } from "../schemas.js";
import CardView from "./CardView.svelte";

export const Card: ComponentDefinition<typeof cardSchema, typeof CardView> = defineComponent({
  name: "Card",
  schema: cardSchema,
  view: CardView,
});
export { cardSchema } from "../schemas.js";
export { default as CardView } from "./CardView.svelte";
