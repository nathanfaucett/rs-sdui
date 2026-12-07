import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { audioPlayerSchema } from "./audio-player.schema.js";
import AudioPlayerView from "./AudioPlayerView.svelte";

export { audioPlayerSchema } from "./audio-player.schema.js";

export const AudioPlayer: ComponentDefinition<
  typeof audioPlayerSchema,
  typeof AudioPlayerView
> = defineComponent({
  name: "AudioPlayer",
  schema: audioPlayerSchema,
  view: AudioPlayerView,
});
export { default as AudioPlayerView } from "./AudioPlayerView.svelte";
