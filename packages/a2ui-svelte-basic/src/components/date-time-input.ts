import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { dateTimeInputSchema } from "./date-time-input.schema.js";
import DateTimeInputView from "./DateTimeInputView.svelte";

export { dateTimeInputSchema } from "./date-time-input.schema.js";

export const DateTimeInput: ComponentDefinition<
  typeof dateTimeInputSchema,
  typeof DateTimeInputView
> = defineComponent({
  name: "DateTimeInput",
  schema: dateTimeInputSchema,
  view: DateTimeInputView,
});
export { default as DateTimeInputView } from "./DateTimeInputView.svelte";
