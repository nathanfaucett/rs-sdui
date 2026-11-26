import { z } from "zod";
import { DynamicNumber, defineFunction } from "../src/authoring.js";

const format = defineFunction({
  name: "format",
  schema: z.object({ value: DynamicNumber, suffix: z.string().optional() }),
  returnType: "string",
  execute: ({ value, suffix }) => `${value.toFixed(2)}${suffix ?? ""}`,
});

const rounded = defineFunction({
  name: "rounded",
  schema: z.object({ value: DynamicNumber }),
  returnType: "number",
  execute: ({ value }) => Math.round(value),
});

const invalid = defineFunction({
  name: "invalid",
  schema: z.object({ value: DynamicNumber }),
  returnType: "number",
  // @ts-expect-error A number-returning function cannot return a string.
  execute: ({ value }) => String(value),
});

void [format, rounded, invalid];
