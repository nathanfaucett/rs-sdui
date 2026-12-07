import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { sliderSchema } from "./slider.schema.js";
import SliderView from "./SliderView.svelte";

export { sliderSchema } from "./slider.schema.js";

export const Slider: ComponentDefinition<
  typeof sliderSchema,
  typeof SliderView
> = defineComponent({
  name: "Slider",
  schema: sliderSchema,
  view: SliderView,
});
export { default as SliderView } from "./SliderView.svelte";
