import {
  type ComponentDefinition,
  DynamicString,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.ts";

export const audioPlayerSchema = z.object({
  url: DynamicString.describe("The URL of the audio to be played."),
  description: DynamicString.describe(
    "A description of the audio, such as a title or summary."
  ).optional(),
  weight: Weight.optional(),
});

export const AudioPlayer: ComponentDefinition<typeof audioPlayerSchema, undefined> =
  defineComponent({
    name: "AudioPlayer",
    schema: audioPlayerSchema,
  });
