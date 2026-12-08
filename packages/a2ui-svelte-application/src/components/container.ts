import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { containerSchema } from "./container.schema.js";
import ContainerView from "./ContainerView.svelte";

export { containerSchema } from "./container.schema.js";

export const Container: ComponentDefinition<
  typeof containerSchema,
  typeof ContainerView
> = defineComponent({
  name: "Container",
  schema: containerSchema,
  view: ContainerView,
});
export { default as ContainerView } from "./ContainerView.svelte";
