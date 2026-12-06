import {
  type ComponentDefinition,
  DynamicString,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.ts";

export const videoSchema = z.object({
  url: DynamicString.describe("The URL of the video to display."),
  posterUrl: DynamicString.describe(
    "The URL of the poster image to display before the video plays."
  ).optional(),
  weight: Weight.optional(),
});

export const Video: ComponentDefinition<typeof videoSchema, undefined> = defineComponent({
  name: "Video",
  schema: videoSchema,
});
