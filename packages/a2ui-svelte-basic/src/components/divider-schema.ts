import { type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.ts";

export const dividerSchema = z.object({
  axis: z
    .enum(["horizontal", "vertical"])
    .default("horizontal")
    .describe("The orientation of the divider."),
  weight: Weight.optional(),
});

export const Divider: ComponentDefinition<typeof dividerSchema, undefined> = defineComponent({
  name: "Divider",
  schema: dividerSchema,
});
