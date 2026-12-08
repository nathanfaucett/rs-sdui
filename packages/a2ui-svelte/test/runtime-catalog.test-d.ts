import type {
  Catalog,
  FunctionImplementation,
  ComponentApi,
} from "@a2ui/web_core";
import type { Component } from "svelte";
import { z } from "zod";
import {
  DynamicNumber,
  DynamicString,
  defineCatalog,
  defineComponent,
  defineFunction,
} from "@sdui/a2ui-core/authoring";
import { createRuntimeCatalog } from "@sdui/a2ui-core/runtime-catalog";

declare const view: Component<{
  label: string;
  setLabel?: (value: string) => void;
}>;
const Metric = defineComponent({
  name: "Metric",
  schema: z.object({ label: DynamicString }),
  view,
});
const double = defineFunction({
  name: "double",
  schema: z.object({ value: DynamicNumber }),
  returnType: "number",
  execute: ({ value }: { value: number }) => value * 2,
});
const definition = defineCatalog({
  catalogId: "https://example.com/catalog.json",
  components: [Metric],
  functions: [double],
});
declare const document: Record<string, unknown>;
const runtime = createRuntimeCatalog(document, definition);

// Verify runtime is a Catalog from the official SDK
const _isCatalog: Catalog<ComponentApi, FunctionImplementation> = runtime;
void _isCatalog;
