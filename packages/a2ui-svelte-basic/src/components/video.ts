import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import VideoView from "./VideoView.svelte";
import { Video as SchemaVideo, videoSchema } from "./video-schema.ts";

export { videoSchema };

export const Video: ComponentDefinition<typeof videoSchema, typeof VideoView> = {
  ...SchemaVideo,
  view: VideoView,
};
export { default as VideoView } from "./VideoView.svelte";
