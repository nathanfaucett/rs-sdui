import { Child, type ComponentDefinition, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";

const Weight = z.number().describe("The relative weight of this component within a Row or Column.");

export const containerSchema = z.object({
  child: Child.describe("The ID of the child component to wrap."),
  maxWidth: z
    .enum(["sm", "md", "lg", "xl", "xxl", "full"])
    .default("lg")
    .describe("Maximum width constraint for the container."),
  padding: z
    .boolean()
    .default(true)
    .describe("Whether to apply responsive padding to the container."),
  weight: Weight.optional(),
});

export const Container: ComponentDefinition<typeof containerSchema, undefined> = defineComponent({
  name: "Container",
  schema: containerSchema,
});
