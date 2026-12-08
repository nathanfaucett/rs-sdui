import { DynamicString } from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.js";

export const audioPlayerSchema = z.object({
  url: DynamicString.describe("The URL of the audio to be played."),
  description: DynamicString.describe(
    "A description of the audio, such as a title or summary.",
  ).optional(),
  weight: Weight.optional(),
});
