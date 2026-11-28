import { type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { videoSchema } from "../schemas.js";
import VideoView from "./VideoView.svelte";

export const Video: ComponentDefinition<typeof videoSchema, typeof VideoView> = defineComponent({
  name: "Video",
  schema: videoSchema,
  view: VideoView,
});
export { videoSchema } from "../schemas.js";
export { default as VideoView } from "./VideoView.svelte";
