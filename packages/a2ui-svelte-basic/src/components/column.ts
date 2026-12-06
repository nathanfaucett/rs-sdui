import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import ColumnView from "./ColumnView.svelte";
import { columnSchema, Column as SchemaColumn } from "./column-schema.ts";

export { columnSchema };

export const Column: ComponentDefinition<typeof columnSchema, typeof ColumnView> = {
  ...SchemaColumn,
  view: ColumnView,
};
export { default as ColumnView } from "./ColumnView.svelte";
