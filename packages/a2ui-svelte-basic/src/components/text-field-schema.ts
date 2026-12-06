import {
  annotateSchema,
  Checkable,
  CheckRule,
  type ComponentDefinition,
  DynamicString,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.ts";

export const textFieldSchema = annotateSchema(
  z.object({
    "@checks": z.array(CheckRule).optional(),
    label: DynamicString.describe("The text label for the input field."),
    value: DynamicString.describe("The value of the text field."),
    placeholder: DynamicString.describe("The placeholder text for the input field.").optional(),
    variant: z
      .enum(["longText", "number", "shortText", "obscured"])
      .default("shortText")
      .describe("The type of input field to display."),
    weight: Weight.optional(),
  }),
  { mixins: [Checkable] }
);

export const TextField: ComponentDefinition<typeof textFieldSchema, undefined> = defineComponent({
  name: "TextField",
  schema: textFieldSchema,
});
