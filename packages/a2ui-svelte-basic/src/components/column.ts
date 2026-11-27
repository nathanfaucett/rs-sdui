import { type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { columnSchema } from "../schemas.js";
import ColumnView from "./ColumnView.svelte";

export const Column: ComponentDefinition<typeof columnSchema, typeof ColumnView> = defineComponent({
  name: "Column",
  schema: columnSchema,
  view: ColumnView,
});
export { columnSchema } from "../schemas.js";
export { default as ColumnView } from "./ColumnView.svelte";
