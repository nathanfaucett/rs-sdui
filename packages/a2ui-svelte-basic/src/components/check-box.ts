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
import { Weight } from "../schemas.js";
import CheckBoxView from "./CheckBoxView.svelte";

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

export const CheckBox: ComponentDefinition<typeof checkBoxSchema, typeof CheckBoxView> =
  defineComponent({
    name: "CheckBox",
    schema: checkBoxSchema,
    view: CheckBoxView,
  });
export { default as CheckBoxView } from "./CheckBoxView.svelte";
