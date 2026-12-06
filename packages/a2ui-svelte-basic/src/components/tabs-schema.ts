import {
  Child,
  type ComponentDefinition,
  DynamicString,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.ts";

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

export const Tabs: ComponentDefinition<typeof tabsSchema, undefined> = defineComponent({
  name: "Tabs",
  schema: tabsSchema,
});
