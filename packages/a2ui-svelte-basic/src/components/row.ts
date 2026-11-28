import { type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { rowSchema } from "../schemas.js";
import RowView from "./RowView.svelte";

export const Row: ComponentDefinition<typeof rowSchema, typeof RowView> = defineComponent({
  name: "Row",
  schema: rowSchema,
  view: RowView,
});
export { rowSchema } from "../schemas.js";
export { default as RowView } from "./RowView.svelte";
