import {
  type ComponentDefinition,
  DynamicString,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.js";
import VideoView from "./VideoView.svelte";

export const videoSchema = z.object({
  url: DynamicString.describe("The URL of the video to display."),
  posterUrl: DynamicString.describe(
    "The URL of the poster image to display before the video plays."
  ).optional(),
  weight: Weight.optional(),
});

export const Video: ComponentDefinition<typeof videoSchema, typeof VideoView> = defineComponent({
  name: "Video",
  schema: videoSchema,
  view: VideoView,
});
export { default as VideoView } from "./VideoView.svelte";
