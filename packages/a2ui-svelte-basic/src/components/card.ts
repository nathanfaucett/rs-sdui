import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { cardSchema } from "./card.schema.js";
import CardView from "./CardView.svelte";

export { cardSchema } from "./card.schema.js";

export const Card: ComponentDefinition<typeof cardSchema, typeof CardView> =
  defineComponent({
    name: "Card",
    schema: cardSchema,
    view: CardView,
  });
export { default as CardView } from "./CardView.svelte";
