import { type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { imageSchema } from "../schemas.js";
import ImageView from "./ImageView.svelte";

export const Image: ComponentDefinition<typeof imageSchema, typeof ImageView> = defineComponent({
  name: "Image",
  schema: imageSchema,
  view: ImageView,
});
export { imageSchema } from "../schemas.js";
export { default as ImageView } from "./ImageView.svelte";
