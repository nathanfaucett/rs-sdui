import {
  annotateSchema,
  Checkable,
  CheckRule,
  DynamicBoolean,
  DynamicString,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.js";

export const checkBoxSchema = annotateSchema(
  z.object({
    "@checks": z.array(CheckRule).optional(),
    label: DynamicString.describe("The text to display next to the checkbox."),
    value: DynamicBoolean.describe(
      "The current state of the checkbox (true for checked, false for unchecked).",
    ),
    weight: Weight.optional(),
  }),
  { mixins: [Checkable] },
);
