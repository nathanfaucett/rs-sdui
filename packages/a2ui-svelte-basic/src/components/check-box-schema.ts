import {
  annotateSchema,
  Checkable,
  CheckRule,
  type ComponentDefinition,
  DynamicBoolean,
  DynamicString,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.ts";

export const checkBoxSchema = annotateSchema(
  z.object({
    "@checks": z.array(CheckRule).optional(),
    label: DynamicString.describe("The text to display next to the checkbox."),
    value: DynamicBoolean.describe(
      "The current state of the checkbox (true for checked, false for unchecked)."
    ),
    weight: Weight.optional(),
  }),
  { mixins: [Checkable] }
);

export const CheckBox: ComponentDefinition<typeof checkBoxSchema, undefined> = defineComponent({
  name: "CheckBox",
  schema: checkBoxSchema,
});
