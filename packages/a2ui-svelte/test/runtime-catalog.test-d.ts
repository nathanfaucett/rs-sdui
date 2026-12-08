import type { Catalog, FunctionImplementation } from "@a2ui/web_core";
import type { Component } from "svelte";
import { z } from "zod";
import {
  DynamicNumber,
  DynamicString,
  defineCatalog,
  defineComponent,
  defineFunction,
} from "../src/authoring.js";
import { createRuntimeCatalog } from "../src/runtime-catalog.js";
import type { ViewComponent } from "../src/view.js";

type Equal<Left, Right> =
  (<Type>() => Type extends Left ? 1 : 2) extends <Type>() => Type extends Right
    ? 1
    : 2
    ? true
    : false;
type Assert<Value extends true> = Value;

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
  execute: ({ value }) => value * 2,
});
const definition = defineCatalog({
  catalogId: "https://example.com/catalog.json",
  components: [Metric],
  functions: [double],
});
declare const document: Record<string, unknown>;
const runtime = createRuntimeCatalog(document, definition);

export type RuntimeUsesOfficialCatalog = Assert<
  Equal<typeof runtime, Catalog<ViewComponent, FunctionImplementation>>
>;
void runtime;
