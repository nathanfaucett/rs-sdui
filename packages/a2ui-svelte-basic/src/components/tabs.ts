import {
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { tabsSchema } from "./tabs.schema.js";
import TabsView from "./TabsView.svelte";

export { tabsSchema } from "./tabs.schema.js";

export const Tabs: ComponentDefinition<typeof tabsSchema, typeof TabsView> =
  defineComponent({
    name: "Tabs",
    schema: tabsSchema,
    view: TabsView,
  });
export { default as TabsView } from "./TabsView.svelte";
