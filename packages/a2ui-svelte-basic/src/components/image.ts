import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import ImageView from "./ImageView.svelte";
import { imageSchema, Image as SchemaImage } from "./image-schema.ts";

export { imageSchema };

export const Image: ComponentDefinition<typeof imageSchema, typeof ImageView> = {
  ...SchemaImage,
  view: ImageView,
};
export { default as ImageView } from "./ImageView.svelte";
