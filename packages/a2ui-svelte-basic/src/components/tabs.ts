import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import TabsView from "./TabsView.svelte";
import { Tabs as SchemaTabs, tabsSchema } from "./tabs-schema.ts";

export { tabsSchema };

export const Tabs: ComponentDefinition<typeof tabsSchema, typeof TabsView> = {
  ...SchemaTabs,
  view: TabsView,
};
export { default as TabsView } from "./TabsView.svelte";
