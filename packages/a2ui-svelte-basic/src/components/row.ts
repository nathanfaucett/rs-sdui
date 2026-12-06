import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import RowView from "./RowView.svelte";
import { rowSchema, Row as SchemaRow } from "./row-schema.ts";

export { rowSchema };

export const Row: ComponentDefinition<typeof rowSchema, typeof RowView> = {
  ...SchemaRow,
  view: RowView,
};
export { default as RowView } from "./RowView.svelte";
