import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import ModalView from "./ModalView.svelte";
import { modalSchema, Modal as SchemaModal } from "./modal-schema.ts";

export { modalSchema };

export const Modal: ComponentDefinition<typeof modalSchema, typeof ModalView> = {
  ...SchemaModal,
  view: ModalView,
};
export { default as ModalView } from "./ModalView.svelte";
