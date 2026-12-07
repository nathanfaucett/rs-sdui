import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { textFieldSchema } from "./text-field.schema.js";
import TextFieldView from "./TextFieldView.svelte";

export { textFieldSchema } from "./text-field.schema.js";

export const TextField: ComponentDefinition<
  typeof textFieldSchema,
  typeof TextFieldView
> = defineComponent({
  name: "TextField",
  schema: textFieldSchema,
  view: TextFieldView,
});
export { default as TextFieldView } from "./TextFieldView.svelte";
