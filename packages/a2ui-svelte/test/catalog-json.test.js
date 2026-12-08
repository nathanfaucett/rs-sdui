import assert from "node:assert/strict";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { z } from "zod";
import {
  annotateSchema,
  Checkable,
  DynamicNumber,
  DynamicString,
  defineCatalog,
  defineComponent,
  defineFunction,
  externalReference,
  localDefinition,
} from "@sdui/a2ui-core/authoring";
import {
  emitCatalogJson,
  stringifyCatalogJson,
  writeCatalogJson,
} from "@sdui/a2ui-core/catalog-json";

const placeholderView = () => {
  throw new Error("The emitter does not execute views");
};

function createDefinition() {
  const Weight = localDefinition("Weight", z.enum(["small", "large"]));
  const boundedText = annotateSchema(
    DynamicString.describe("The minimum allowed date/time in ISO 8601 format."),
    {
      allOf: [
        {
          if: { type: "string" },
          // biome-ignore lint/suspicious/noThenProperty: JSON Schema requires the `then` keyword.
          then: {
            oneOf: [
              { format: "date" },
              { format: "time" },
              { format: "date-time" },
            ],
          },
        },
      ],
    },
  );
  const metricSchema = annotateSchema(
    z.object({
      label: DynamicString.describe("The metric label."),
      weight: Weight,
      min: boundedText.optional(),
    }),
    {
      mixins: [Checkable],
      required: ["weight", "label"],
      closure: "unevaluatedProperties",
    },
  );
  const MetricCard = defineComponent({
    name: "MetricCard",
    schema: metricSchema,
    view: placeholderView,
    allowedParents: ["Column"],
    metadata: { extensions: { example_metric: true } },
  });
  const formatMetric = defineFunction({
    name: "formatMetric",
    description: "Formats a metric.",
    schema: z.object({ value: DynamicNumber }),
    returnType: "string",
    allowedCallers: "rendererOrAgent",
    requiresUserActivation: true,
    execute: ({ value }) => String(value),
  });

  return defineCatalog({
    catalogId: "https://example.com/catalogs/operations.json",
    title: "Operations Catalog",
    description: "Application-owned operations components.",
    instructions: "Use MetricCard for operations metrics.",
    components: [MetricCard],
    functions: [formatMetric],
    definitions: [Weight],
  });
}

test("emits ordered A2UI JSON with references, mixins, definitions, and function metadata", () => {
  const document = emitCatalogJson(createDefinition());
  assert.equal(
    document.$schema,
    "https://json-schema.org/draft/2020-12/schema",
  );
  assert.equal(document.$id, "https://example.com/catalogs/operations.json");
  assert.equal(document.protocolVersion, "1.0");
  assert.equal(document.title, "Operations Catalog");
  assert.equal(
    document.catalogId,
    "https://example.com/catalogs/operations.json",
  );

  const component = document.components.MetricCard;
  assert.equal(component.type, "object");
  assert.deepEqual(component.allowedParents, ["Column"]);
  assert.deepEqual(component.metadata, {
    extensions: { example_metric: true },
  });
  assert.deepEqual(component.allOf[0], {
    $ref: "common_types.json#/$defs/Checkable",
  });
  const own = component.allOf[1];
  assert.deepEqual(Object.keys(own.properties), [
    "component",
    "label",
    "weight",
    "min",
  ]);
  assert.deepEqual(own.required, ["component", "weight", "label"]);
  assert.equal(own.unevaluatedProperties, false);
  assert.equal(own.additionalProperties, undefined);
  assert.deepEqual(own.properties.component, { const: "MetricCard" });
  assert.deepEqual(own.properties.label, {
    $ref: "common_types.json#/$defs/DynamicString",
    description: "The metric label.",
  });
  assert.deepEqual(own.properties.weight, { $ref: "#/$defs/Weight" });
  assert.deepEqual(own.properties.min.allOf[0], {
    $ref: "common_types.json#/$defs/DynamicString",
  });
  assert.deepEqual(own.properties.min.allOf[1].if, { type: "string" });

  const fn = document.functions.formatMetric;
  assert.equal(fn.description, "Formats a metric.");
  assert.equal(fn.returnType, "string");
  assert.equal(fn.allowedCallers, "rendererOrAgent");
  assert.equal(fn.requiresUserActivation, true);
  assert.deepEqual(fn.properties["@call"], { const: "formatMetric" });
  assert.deepEqual(fn.properties.catalogId, { type: "string" });
  assert.deepEqual(fn.properties.args.properties.value, {
    $ref: "common_types.json#/$defs/DynamicNumber",
  });
  assert.deepEqual(fn.required, ["@call", "args"]);
  assert.equal(fn.unevaluatedProperties, false);

  assert.deepEqual(document.$defs.anyComponent, {
    oneOf: [{ $ref: "#/components/MetricCard" }],
    discriminator: { propertyName: "component" },
  });
  assert.deepEqual(document.$defs.anyFunction, {
    oneOf: [{ $ref: "#/functions/formatMetric" }],
  });
  assert.deepEqual(document.$defs.Weight, {
    type: "string",
    enum: ["small", "large"],
  });
  assert.deepEqual(Object.keys(document.$defs), [
    "anyComponent",
    "anyFunction",
    "Weight",
  ]);
  assert.equal(
    stringifyCatalogJson(createDefinition()),
    stringifyCatalogJson(createDefinition()),
  );
});

test("rejects unsupported Zod constructs with their catalog path", () => {
  const Bad = defineComponent({
    name: "Bad",
    schema: z.object({ value: z.bigint() }),
    view: placeholderView,
  });
  const definition = defineCatalog({
    catalogId: "https://example.com/catalogs/bad.json",
    components: [Bad],
  });

  assert.throws(
    () => emitCatalogJson(definition),
    (error) => {
      assert.match(error.message, /\/components\/Bad\/properties\/value/);
      assert.match(error.message, /BigInt/);
      return true;
    },
  );
});

test("custom external references use the configured common types URI", () => {
  const Text = defineComponent({
    name: "Text",
    schema: z.object({ text: externalReference(z.string(), "DynamicString") }),
    view: placeholderView,
  });
  const document = emitCatalogJson(
    defineCatalog({
      catalogId: "https://example.com/catalog.json",
      commonTypesUri: "https://a2ui.org/specification/v1_0/common_types.json",
      components: [Text],
    }),
  );
  assert.equal(
    document.components.Text.properties.text.$ref,
    "https://a2ui.org/specification/v1_0/common_types.json#/$defs/DynamicString",
  );
});

test("writes deterministic catalog JSON without changing its document", async () => {
  const directory = await mkdtemp(join(tmpdir(), "a2ui-svelte-catalog-"));
  const path = join(directory, "catalog.json");
  try {
    const definition = createDefinition();
    await writeCatalogJson(path, definition);
    const first = await readFile(path, "utf8");
    await writeCatalogJson(path, definition);
    const second = await readFile(path, "utf8");
    assert.equal(first, stringifyCatalogJson(definition));
    assert.equal(second, first);
    assert.ok(first.endsWith("\n"));
    assert.deepEqual(JSON.parse(first), emitCatalogJson(definition));
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});
