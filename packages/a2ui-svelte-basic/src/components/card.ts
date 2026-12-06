import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import CardView from "./CardView.svelte";
import { cardSchema, Card as SchemaCard } from "./card-schema.ts";

export { cardSchema };

export const Card: ComponentDefinition<typeof cardSchema, typeof CardView> = {
  ...SchemaCard,
  view: CardView,
};
export { default as CardView } from "./CardView.svelte";
