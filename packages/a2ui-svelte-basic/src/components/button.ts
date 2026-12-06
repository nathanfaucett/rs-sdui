import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import ButtonView from "./ButtonView.svelte";
import { buttonSchema, Button as SchemaButton } from "./button-schema.ts";

export { buttonSchema };

export const Button: ComponentDefinition<typeof buttonSchema, typeof ButtonView> = {
  ...SchemaButton,
  view: ButtonView,
};
export { default as ButtonView } from "./ButtonView.svelte";
