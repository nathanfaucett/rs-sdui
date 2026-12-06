import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import SliderView from "./SliderView.svelte";
import { Slider as SchemaSlider, sliderSchema } from "./slider-schema.ts";

export { sliderSchema };

export const Slider: ComponentDefinition<typeof sliderSchema, typeof SliderView> = {
  ...SchemaSlider,
  view: SliderView,
};
export { default as SliderView } from "./SliderView.svelte";
