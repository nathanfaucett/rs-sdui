import { z } from "zod";
import { DynamicNumber, defineFunction } from "@sdui/a2ui-core/authoring";

const format = defineFunction({
  name: "format",
  schema: z.object({ value: DynamicNumber, suffix: z.string() }),
  returnType: "string",
  execute: ({ value, suffix }: { value: number; suffix: string }) =>
    `${value.toFixed(2)}${suffix}`,
});

const rounded = defineFunction({
  name: "rounded",
  schema: z.object({ value: DynamicNumber }),
  returnType: "number",
  execute: ({ value }: { value: number }) => Math.round(value),
});

const invalid = defineFunction({
  name: "invalid",
  schema: z.object({ value: DynamicNumber }),
  returnType: "number",
  // @ts-expect-error A number-returning function cannot return a string.
  execute: ({ value }: { value: number }) => String(value),
});

void [format, rounded, invalid];
