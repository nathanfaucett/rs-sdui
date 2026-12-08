import assert from "node:assert/strict";
import { test } from "node:test";
import { Catalog } from "@a2ui/web_core";
import { z } from "zod";
import {
  DynamicNumber,
  DynamicString,
  defineCatalog,
  defineComponent,
  defineFunction,
} from "@sdui/a2ui-core/authoring";
import { emitCatalogJson } from "@sdui/a2ui-core/catalog-json";
import { createRuntimeCatalog } from "@sdui/a2ui-core/runtime-catalog";

const view = () => {
  throw new Error("Not rendered in this test");
};
const MetricCard = defineComponent({
  name: "MetricCard",
  schema: z.object({ label: DynamicString, value: DynamicNumber }),
  view,
});
const double = defineFunction({
  name: "double",
  schema: z.object({ value: z.number() }),
  returnType: "number",
  description: "Doubles a number.",
  execute: ({ value }) => value * 2,
});
const definition = defineCatalog({
  catalogId: "https://example.com/catalogs/runtime.json",
  title: "Runtime test",
  components: [MetricCard],
  functions: [double],
});

test("loads SDK schemas and preserves the document when views and functions attach", async () => {
  const document = emitCatalogJson(definition);
  const schemaOnly = Catalog.fromJson(document);
  assert.deepEqual(schemaOnly.toJson(), document);

  const runtime = createRuntimeCatalog(document, definition);
  assert.ok(runtime instanceof Catalog);
  assert.deepEqual(runtime.toJson(), document);
  assert.equal(runtime.components.get("MetricCard").view, view);
  assert.notEqual(
    runtime.components.get("MetricCard").schema,
    MetricCard.schema,
  );
  assert.ok(runtime.components.get("MetricCard").schema._def);

  const implementation = runtime.functions.get("double");
  assert.equal(typeof implementation.execute, "function");
  assert.equal(await implementation.execute({ value: 4 }, undefined), 8);
  assert.deepEqual(runtime.toJson(), document);
});

test("rejects missing views and function implementations", () => {
  const document = emitCatalogJson(definition);
  assert.throws(
    () =>
      createRuntimeCatalog(document, {
        catalogId: definition.catalogId,
        components: [],
      }),
    /MetricCard.*view/i,
  );
  assert.throws(
    () =>
      createRuntimeCatalog(document, {
        catalogId: definition.catalogId,
        components: [MetricCard],
      }),
    /double.*implementation/i,
  );
});
