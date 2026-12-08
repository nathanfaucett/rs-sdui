import { z } from "zod";
import { Weight } from "../weight.js";

export const dividerSchema = z.object({
  axis: z
    .enum(["horizontal", "vertical"])
    .default("horizontal")
    .describe("The orientation of the divider."),
  weight: Weight.optional(),
});
