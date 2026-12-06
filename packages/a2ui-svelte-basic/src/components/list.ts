import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import ListView from "./ListView.svelte";
import { listSchema, List as SchemaList } from "./list-schema.ts";

export { listSchema };

export const List: ComponentDefinition<typeof listSchema, typeof ListView> = {
  ...SchemaList,
  view: ListView,
};
export { default as ListView } from "./ListView.svelte";
