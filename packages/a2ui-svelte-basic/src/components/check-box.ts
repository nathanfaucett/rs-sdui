import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { checkBoxSchema } from "./check-box.schema.js";
import CheckBoxView from "./CheckBoxView.svelte";

export { checkBoxSchema } from "./check-box.schema.js";

export const CheckBox: ComponentDefinition<
  typeof checkBoxSchema,
  typeof CheckBoxView
> = defineComponent({
  name: "CheckBox",
  schema: checkBoxSchema,
  view: CheckBoxView,
});
export { default as CheckBoxView } from "./CheckBoxView.svelte";
