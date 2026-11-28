import {
  DynamicNumber,
  DynamicString,
  defineCatalog,
  defineComponent,
  defineFunction,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import OperationsTextView from "./OperationsTextView.svelte";

export const operationsTextSchema = z.object({
  text: DynamicString.describe("The application-owned label."),
  value: DynamicString.describe("The formatted application-owned value."),
});

export const OperationsText = defineComponent({
  name: "Text",
  schema: operationsTextSchema,
  view: OperationsTextView,
});

export const formatOperationsValue = defineFunction({
  name: "formatOperationsValue",
  description: "Formats a number with an application-owned suffix.",
  schema: z.object({
    value: DynamicNumber,
    suffix: DynamicString,
  }),
  returnType: "string",
  execute: ({ value, suffix }) => `${value}${suffix}`,
});

export const operationsDefinition = defineCatalog({
  catalogId: "https://example.com/catalogs/operations.json",
  title: "Operations Catalog",
  description: "Application-owned operations components and functions.",
  instructions: "Use the operations Text implementation only with an explicit catalogId.",
  components: [OperationsText],
  functions: [formatOperationsValue],
});
