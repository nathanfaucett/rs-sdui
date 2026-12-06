import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import TextFieldView from "./TextFieldView.svelte";
import { TextField as SchemaTextField, textFieldSchema } from "./text-field-schema.ts";

export { textFieldSchema };

export const TextField: ComponentDefinition<typeof textFieldSchema, typeof TextFieldView> = {
  ...SchemaTextField,
  view: TextFieldView,
};
export { default as TextFieldView } from "./TextFieldView.svelte";
