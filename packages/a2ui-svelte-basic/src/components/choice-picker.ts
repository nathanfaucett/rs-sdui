import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import ChoicePickerView from "./ChoicePickerView.svelte";
import { choicePickerSchema, ChoicePicker as SchemaChoicePicker } from "./choice-picker-schema.ts";

export { choicePickerSchema };

export const ChoicePicker: ComponentDefinition<typeof choicePickerSchema, typeof ChoicePickerView> =
  {
    ...SchemaChoicePicker,
    view: ChoicePickerView,
  };
export { default as ChoicePickerView } from "./ChoicePickerView.svelte";
