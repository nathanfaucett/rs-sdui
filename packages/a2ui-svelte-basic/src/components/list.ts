import { type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { listSchema } from "../schemas.js";
import ListView from "./ListView.svelte";

export const List: ComponentDefinition<typeof listSchema, typeof ListView> = defineComponent({
  name: "List",
  schema: listSchema,
  view: ListView,
});
export { listSchema } from "../schemas.js";
export { default as ListView } from "./ListView.svelte";
