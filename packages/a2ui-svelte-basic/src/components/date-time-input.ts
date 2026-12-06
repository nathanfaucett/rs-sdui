import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import DateTimeInputView from "./DateTimeInputView.svelte";
import {
  dateTimeInputSchema,
  DateTimeInput as SchemaDateTimeInput,
} from "./date-time-input-schema.ts";

export { dateTimeInputSchema };

export const DateTimeInput: ComponentDefinition<
  typeof dateTimeInputSchema,
  typeof DateTimeInputView
> = {
  ...SchemaDateTimeInput,
  view: DateTimeInputView,
};
export { default as DateTimeInputView } from "./DateTimeInputView.svelte";
