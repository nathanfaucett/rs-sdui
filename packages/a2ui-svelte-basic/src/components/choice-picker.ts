import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { choicePickerSchema } from "./choice-picker.schema.js";
import ChoicePickerView from "./ChoicePickerView.svelte";

export { choicePickerSchema } from "./choice-picker.schema.js";

export const ChoicePicker: ComponentDefinition<
  typeof choicePickerSchema,
  typeof ChoicePickerView
> = defineComponent({
  name: "ChoicePicker",
  schema: choicePickerSchema,
  view: ChoicePickerView,
});
export { default as ChoicePickerView } from "./ChoicePickerView.svelte";
