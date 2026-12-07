import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { buttonSchema } from "./button.schema.js";
import ButtonView from "./ButtonView.svelte";

export { buttonSchema } from "./button.schema.js";

export const Button: ComponentDefinition<
  typeof buttonSchema,
  typeof ButtonView
> = defineComponent({
  name: "Button",
  schema: buttonSchema,
  view: ButtonView,
});
export { default as ButtonView } from "./ButtonView.svelte";
