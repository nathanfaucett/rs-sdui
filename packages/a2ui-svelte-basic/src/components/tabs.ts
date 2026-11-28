import {
  Child,
  type ComponentDefinition,
  defineComponent,
  DynamicString,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../schemas.js";
import TabsView from "./TabsView.svelte";

export const tabsSchema = z.object({
  tabs: z
    .array(
      z
        .object({
          title: DynamicString.describe("The tab title."),
          child: Child.describe("The ID of the child component."),
        })
        .strict()
    )
    .min(1)
    .describe(
      "An array of objects, where each object defines a tab with a title and a child component."
    ),
  weight: Weight.optional(),
});

export const Tabs: ComponentDefinition<typeof tabsSchema, typeof TabsView> = defineComponent({
  name: "Tabs",
  schema: tabsSchema,
  view: TabsView,
});
export { default as TabsView } from "./TabsView.svelte";
