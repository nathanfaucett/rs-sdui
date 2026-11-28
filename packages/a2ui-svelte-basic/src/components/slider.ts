import {
  annotateSchema,
  Checkable,
  CheckRule,
  type ComponentDefinition,
  DynamicNumber,
  DynamicString,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../schemas.js";
import SliderView from "./SliderView.svelte";

export const sliderSchema = annotateSchema(
  z.object({
    "@checks": z.array(CheckRule).optional(),
    label: DynamicString.describe("The label for the slider.").optional(),
    min: z.number().default(0).describe("The minimum value of the slider."),
    max: z.number().describe("The maximum value of the slider."),
    value: DynamicNumber.describe("The current value of the slider."),
    steps: annotateSchema(
      // Zod `.int()` also emits safe-integer bounds that Basic does not declare.
      z.number().min(1).refine(Number.isInteger),
      { keywords: { type: "integer" } }
    )
      .optional()
      .describe(
        "The number of discrete divisions in the slider range. If specified, the slider will snap to discrete values."
      ),
    weight: Weight.optional(),
  }),
  { mixins: [Checkable], required: ["value", "max"] }
);

export const Slider: ComponentDefinition<typeof sliderSchema, typeof SliderView> = defineComponent({
  name: "Slider",
  schema: sliderSchema,
  view: SliderView,
});
export { default as SliderView } from "./SliderView.svelte";
