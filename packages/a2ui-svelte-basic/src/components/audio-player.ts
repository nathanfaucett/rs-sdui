import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import AudioPlayerView from "./AudioPlayerView.svelte";
import { audioPlayerSchema, AudioPlayer as SchemaAudioPlayer } from "./audio-player-schema.ts";

export { audioPlayerSchema };

export const AudioPlayer: ComponentDefinition<typeof audioPlayerSchema, typeof AudioPlayerView> = {
  ...SchemaAudioPlayer,
  view: AudioPlayerView,
};
export { default as AudioPlayerView } from "./AudioPlayerView.svelte";
