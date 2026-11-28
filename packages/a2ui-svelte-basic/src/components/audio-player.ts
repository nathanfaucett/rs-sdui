import { type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { audioPlayerSchema } from "../schemas.js";
import AudioPlayerView from "./AudioPlayerView.svelte";

export const AudioPlayer: ComponentDefinition<typeof audioPlayerSchema, typeof AudioPlayerView> =
  defineComponent({
    name: "AudioPlayer",
    schema: audioPlayerSchema,
    view: AudioPlayerView,
  });
export { audioPlayerSchema } from "../schemas.js";
export { default as AudioPlayerView } from "./AudioPlayerView.svelte";
