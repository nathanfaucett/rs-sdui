import {
  annotateSchema,
  Checkable,
  CheckRule,
  type ComponentDefinition,
  DynamicString,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../schemas.js";
import DateTimeInputView from "./DateTimeInputView.svelte";

const iso8601Bound = {
  if: { type: "string" },
  // biome-ignore lint/suspicious/noThenProperty: JSON Schema "then" is conditional syntax, not a Promise.
  then: { oneOf: [{ format: "date" }, { format: "time" }, { format: "date-time" }] },
};

export const dateTimeInputSchema = annotateSchema(
  z.object({
    "@checks": z.array(CheckRule).optional(),
    value: DynamicString.describe(
      "The selected date and/or time value in ISO 8601 format. If not yet set, initialize with an empty string."
    ),
    enableDate: z.boolean().default(false).describe("If true, allows the user to select a date."),
    enableTime: z.boolean().default(false).describe("If true, allows the user to select a time."),
    min: annotateSchema(
      DynamicString.describe("The minimum allowed date/time in ISO 8601 format."),
      { allOf: [iso8601Bound] }
    ).optional(),
    max: annotateSchema(
      DynamicString.describe("The maximum allowed date/time in ISO 8601 format."),
      { allOf: [iso8601Bound] }
    ).optional(),
    label: DynamicString.describe("The text label for the input field.").optional(),
    weight: Weight.optional(),
  }),
  { mixins: [Checkable] }
);

export const DateTimeInput: ComponentDefinition<
  typeof dateTimeInputSchema,
  typeof DateTimeInputView
> = defineComponent({
  name: "DateTimeInput",
  schema: dateTimeInputSchema,
  view: DateTimeInputView,
});
export { default as DateTimeInputView } from "./DateTimeInputView.svelte";
