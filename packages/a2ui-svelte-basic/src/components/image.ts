import {
  type ComponentDefinition,
  DynamicString,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.js";
import ImageView from "./ImageView.svelte";

export const imageSchema = z.object({
  url: DynamicString.describe("The URL of the image to display."),
  description: DynamicString.describe("Accessibility text for the image.").optional(),
  fit: z
    .enum(["contain", "cover", "fill", "none", "scaleDown"])
    .default("fill")
    .describe(
      "Specifies how the image should be resized to fit its container. This corresponds to the CSS 'object-fit' property."
    ),
  variant: z
    .enum(["icon", "avatar", "smallFeature", "mediumFeature", "largeFeature", "header"])
    .default("mediumFeature")
    .describe("A hint for the image size and style."),
  weight: Weight.optional(),
});

export const Image: ComponentDefinition<typeof imageSchema, typeof ImageView> = defineComponent({
  name: "Image",
  schema: imageSchema,
  view: ImageView,
});
export { default as ImageView } from "./ImageView.svelte";
