import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import CheckBoxView from "./CheckBoxView.svelte";
import { checkBoxSchema, CheckBox as SchemaCheckBox } from "./check-box-schema.ts";

export { checkBoxSchema };

export const CheckBox: ComponentDefinition<typeof checkBoxSchema, typeof CheckBoxView> = {
  ...SchemaCheckBox,
  view: CheckBoxView,
};
export { default as CheckBoxView } from "./CheckBoxView.svelte";
