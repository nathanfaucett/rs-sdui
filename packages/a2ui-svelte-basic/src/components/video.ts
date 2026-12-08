import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-core/authoring";
import { videoSchema } from "./video.schema.js";
import VideoView from "./VideoView.svelte";

export { videoSchema } from "./video.schema.js";

export const Video: ComponentDefinition<typeof videoSchema, typeof VideoView> =
  defineComponent({
    name: "Video",
    schema: videoSchema,
    view: VideoView,
  });
export { default as VideoView } from "./VideoView.svelte";
