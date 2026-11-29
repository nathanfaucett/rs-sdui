import {
  annotateSchema,
  Checkable,
  CheckRule,
  type ComponentDefinition,
  DynamicString,
  DynamicStringList,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../schemas.js";
import ChoicePickerView from "./ChoicePickerView.svelte";

export const choicePickerSchema = annotateSchema(
  z
    .object({
      "@checks": z.array(CheckRule).optional(),
      label: DynamicString.describe("The label for the group of options.").optional(),
      variant: z
        .enum(["multipleSelection", "mutuallyExclusive"])
        .default("mutuallyExclusive")
        .describe("A hint for how the choice picker should be displayed and behave."),
      options: z
        .array(
          z
            .object({
              label: DynamicString.describe("The text to display for this option."),
              value: z.string().describe("The stable value associated with this option."),
            })
            .strict()
        )
        .describe("The list of available options to choose from."),
      value: DynamicStringList.describe(
        "The list of currently selected values. This should be bound to a string array in the data model."
      ),
      displayStyle: z
        .enum(["checkbox", "chips"])
        .default("checkbox")
        .describe("The display style of the component."),
      filterable: z
        .boolean()
        .default(false)
        .describe("If true, displays a search input to filter the options."),
      weight: Weight.optional(),
    })
    .describe("A component that allows selecting one or more options from a list."),
  { mixins: [Checkable] }
);

export const ChoicePicker: ComponentDefinition<typeof choicePickerSchema, typeof ChoicePickerView> =
  defineComponent({
    name: "ChoicePicker",
    schema: choicePickerSchema,
    view: ChoicePickerView,
  });
export { default as ChoicePickerView } from "./ChoicePickerView.svelte";
