import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { rowSchema } from "./row.schema.js";
import RowView from "./RowView.svelte";

export { rowSchema } from "./row.schema.js";

export const Row: ComponentDefinition<typeof rowSchema, typeof RowView> =
  defineComponent({
    name: "Row",
    schema: rowSchema,
    view: RowView,
  });
export { default as RowView } from "./RowView.svelte";
