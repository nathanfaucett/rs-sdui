import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { columnSchema } from "./column.schema.js";
import ColumnView from "./ColumnView.svelte";

export { columnSchema } from "./column.schema.js";

export const Column: ComponentDefinition<
  typeof columnSchema,
  typeof ColumnView
> = defineComponent({
  name: "Column",
  schema: columnSchema,
  view: ColumnView,
});
export { default as ColumnView } from "./ColumnView.svelte";
