import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { listSchema } from "./list.schema.js";
import ListView from "./ListView.svelte";

export { listSchema } from "./list.schema.js";

export const List: ComponentDefinition<typeof listSchema, typeof ListView> =
  defineComponent({
    name: "List",
    schema: listSchema,
    view: ListView,
  });
export { default as ListView } from "./ListView.svelte";
