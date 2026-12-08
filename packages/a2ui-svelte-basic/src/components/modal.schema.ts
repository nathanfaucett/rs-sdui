import { Child } from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.js";

export const modalSchema = z.object({
  trigger: Child.describe(
    "The ID of the component that opens the modal when interacted with (e.g., a button).",
  ),
  content: Child.describe(
    "The ID of the component to be displayed inside the modal.",
  ),
  weight: Weight.optional(),
});
