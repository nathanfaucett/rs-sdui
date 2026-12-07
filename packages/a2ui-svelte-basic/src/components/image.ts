import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { imageSchema } from "./image.schema.js";
import ImageView from "./ImageView.svelte";

export { imageSchema } from "./image.schema.js";

export const Image: ComponentDefinition<typeof imageSchema, typeof ImageView> =
  defineComponent({
    name: "Image",
    schema: imageSchema,
    view: ImageView,
  });
export { default as ImageView } from "./ImageView.svelte";
