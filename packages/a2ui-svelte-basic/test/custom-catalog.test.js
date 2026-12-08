import assert from "node:assert/strict";
import { test } from "node:test";
import { Catalog, MessageProcessor } from "@a2ui/web_core";
import { A2uiSurface } from "@sdui/a2ui-svelte";
import {
  emitCatalogJson,
  stringifyCatalogJson,
} from "@sdui/a2ui-svelte/catalog-json";
import { createRuntimeCatalog } from "@sdui/a2ui-svelte/runtime-catalog";
import { flushSync, mount, unmount } from "svelte";
import { basicCatalog, CATALOG_ID } from "../dist/index.js";
import { document, target } from "./dom.js";
import {
  formatOperationsValue,
  OperationsText,
  operationsDefinition,
} from "./fixtures/operations.js";

test("an application-owned catalog emits deterministic JSON and round-trips", () => {
  const catalogDocument = emitCatalogJson(operationsDefinition);
  assert.equal(
    stringifyCatalogJson(operationsDefinition),
    stringifyCatalogJson(operationsDefinition),
  );
  assert.deepEqual(Object.keys(catalogDocument.components), ["Text"]);
  assert.deepEqual(Object.keys(catalogDocument.functions), [
    "formatOperationsValue",
  ]);
  assert.equal(
    catalogDocument.components.Text.properties.component.const,
    "Text",
  );
  assert.equal(
    catalogDocument.functions.formatOperationsValue.returnType,
    "string",
  );
  assert.equal(OperationsText.name, "Text");
  assert.equal(formatOperationsValue.name, "formatOperationsValue");
  assert.deepEqual(Catalog.fromJson(catalogDocument).toJson(), catalogDocument);

  const runtime = createRuntimeCatalog(catalogDocument, operationsDefinition);
  assert.deepEqual(runtime.toJson(), catalogDocument);
  assert.equal(runtime.components.get("Text").view, OperationsText.view);
  assert.equal(
    runtime.functions
      .get("formatOperationsValue")
      .execute({ value: 7, suffix: " units" }, undefined),
    "7 units",
  );
});

test("duplicate Text names render beside Basic by implementation identity", async (t) => {
  const catalogDocument = emitCatalogJson(operationsDefinition);
  const operationsCatalog = createRuntimeCatalog(
    catalogDocument,
    operationsDefinition,
  );
  const processor = new MessageProcessor([basicCatalog, operationsCatalog]);
  processor.processMessages({
    version: "1.0",
    createSurface: {
      surfaceId: "main",
      catalogId: CATALOG_ID,
      components: [
        { id: "root", component: "Column", children: ["basic", "operations"] },
        { id: "basic", component: "Text", text: "Basic implementation" },
        {
          id: "operations",
          component: "Text",
          "@catalogId": operationsDefinition.catalogId,
          text: "Operations implementation",
          value: {
            "@call": "formatOperationsValue",
            catalogId: operationsDefinition.catalogId,
            args: { value: 7, suffix: " units" },
          },
        },
      ],
    },
  });
  const surface = processor.getSurface("main");
  assert.ok(surface);
  assert.equal(surface.componentsModel.get("basic").catalog, basicCatalog);
  assert.equal(
    surface.componentsModel.get("operations").catalog,
    operationsCatalog,
  );

  const app = mount(A2uiSurface, { target: target(), props: { surface } });
  flushSync();
  t.after(async () => {
    await unmount(app);
    processor.dispose();
    document.body.replaceChildren();
  });

  const basicText = document.querySelectorAll("[data-a2ui-text]");
  const operationsText = document.querySelectorAll("[data-operations-text]");
  assert.equal(basicText.length, 1);
  assert.equal(operationsText.length, 1);
  assert.match(basicText[0].textContent, /Basic implementation/);
  assert.equal(
    operationsText[0].textContent,
    "Operations implementation: 7 units",
  );
});
