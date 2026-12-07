import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { modalSchema } from "./modal.schema.js";
import ModalView from "./ModalView.svelte";

export { modalSchema } from "./modal.schema.js";

export const Modal: ComponentDefinition<typeof modalSchema, typeof ModalView> =
  defineComponent({
    name: "Modal",
    schema: modalSchema,
    view: ModalView,
  });
export { default as ModalView } from "./ModalView.svelte";
