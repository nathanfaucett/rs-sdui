import assert from "node:assert/strict";
import { test } from "node:test";
import { Catalog, MessageProcessor } from "@a2ui/web_core";
import {
  Action,
  ChildList,
  DynamicString,
  defineCatalog,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { emitCatalogJson } from "@sdui/a2ui-svelte/catalog-json";
import { createRuntimeCatalog } from "@sdui/a2ui-svelte/runtime-catalog";
import { flushSync, mount, unmount } from "svelte";
import { z } from "zod";
import hostDocument from "../catalog.json" with { type: "json" };
import { applicationHostDefinition } from "../dist/definitions.js";
import {
  A2uiApplication,
  APPLICATION_HOST_CATALOG_ID,
  applicationHostCatalog,
} from "../dist/index.js";
import { document, target } from "./dom.js";
import ActionView from "./fixtures/ActionView.svelte";
import LabelView from "./fixtures/LabelView.svelte";
import StackView from "./fixtures/StackView.svelte";

const Text = defineComponent({
  name: "Text",
  schema: z.object({ text: DynamicString }),
  view: LabelView,
});
const Button = defineComponent({
  name: "Button",
  schema: z.object({ label: DynamicString, action: Action }),
  view: ActionView,
});
const Column = defineComponent({
  name: "Column",
  schema: z.object({ children: ChildList }),
  view: StackView,
});
const definition = defineCatalog({
  catalogId: "https://example.com/catalogs/host-test.json",
  title: "Application host test",
  components: [Text, Button, Column],
});
const runtime = createRuntimeCatalog(emitCatalogJson(definition), definition);

function createProcessor(outbound = []) {
  return new MessageProcessor([runtime, applicationHostCatalog], undefined, {
    unifiedOutbound: true,
    outboundListener: (message) => outbound.push(message),
  });
}

function parentMessage() {
  return {
    version: "1.0",
    createSurface: {
      surfaceId: "main",
      catalogId: definition.catalogId,
      components: [
        {
          id: "root",
          component: "Column",
          children: ["leftHost", "rightHost"],
        },
        {
          id: "leftHost",
          component: "ApplicationHost",
          "@catalogId": APPLICATION_HOST_CATALOG_ID,
          targetSurfaceId: "main/left",
        },
        {
          id: "rightHost",
          component: "ApplicationHost",
          "@catalogId": APPLICATION_HOST_CATALOG_ID,
          targetSurfaceId: "main/right",
        },
      ],
      dataModel: {},
    },
  };
}

function childMessage(surfaceId, component) {
  return {
    version: "1.0",
    createSurface: {
      surfaceId,
      catalogId: definition.catalogId,
      components: [component],
      dataModel: { label: "Right" },
    },
  };
}

test("ApplicationHost catalog validates a dynamic surface string without defining Surface", () => {
  assert.deepEqual(emitCatalogJson(applicationHostDefinition), hostDocument);
  assert.deepEqual(Catalog.fromJson(hostDocument).toJson(), hostDocument);
  assert.deepEqual(applicationHostCatalog.toJson(), hostDocument);
  assert.equal(hostDocument.components.Surface, undefined);
  assert.deepEqual(
    hostDocument.components.ApplicationHost.properties.targetSurfaceId,
    {
      $ref: "common_types.json#/$defs/DynamicString",
      description: "The canonical surface ID rendered inside this host.",
    },
  );
  assert.deepEqual(hostDocument.components.ApplicationHost.required, [
    "component",
    "targetSurfaceId",
  ]);
});

test("hosts progressively render independent surfaces, actions, and deletion", async () => {
  const outbound = [];
  const processor = createProcessor(outbound);
  const app = mount(A2uiApplication, {
    target: target(),
    props: { processor, surfaceId: "main" },
  });

  try {
    processor.processMessages(parentMessage());
    flushSync();
    assert.equal(
      document.querySelectorAll("[data-application-host-placeholder]").length,
      2,
    );
    assert.equal(document.querySelectorAll("[data-label]").length, 0);

    processor.processMessages(
      childMessage("main/left", {
        id: "root",
        component: "Text",
        text: "Left",
      }),
    );
    flushSync();
    assert.equal(
      document.querySelectorAll("[data-application-host-placeholder]").length,
      1,
    );
    assert.equal(document.querySelector("[data-label]").textContent, "Left");

    processor.processMessages(
      childMessage("main/right", {
        id: "root",
        component: "Button",
        label: { "@path": "/label" },
        action: { event: { name: "select" } },
      }),
    );
    flushSync();
    assert.equal(
      document.querySelectorAll("[data-application-host-placeholder]").length,
      0,
    );
    const button = document.querySelector("[data-action]");
    assert.equal(button.textContent, "Right");
    button.click();
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.equal(outbound.length, 1);
    assert.equal(outbound[0].version, "1.0");
    assert.equal(outbound[0].action.name, "select");
    assert.equal(outbound[0].action.surfaceId, "main/right");
    assert.equal(outbound[0].action.sourceComponentId, "root");

    processor.processMessages({
      version: "1.0",
      updateDataModel: {
        surfaceId: "main/right",
        path: "/label",
        value: "Updated",
      },
    });
    flushSync();
    assert.equal(button.textContent, "Updated");

    processor.processMessages({
      version: "1.0",
      deleteSurface: { surfaceId: "main/left" },
    });
    flushSync();
    assert.equal(document.body.textContent.includes("Left"), false);
    assert.equal(
      document.querySelectorAll("[data-application-host-placeholder]").length,
      1,
    );
    assert.equal(
      document.querySelector("[data-action]").textContent,
      "Updated",
    );
  } finally {
    await unmount(app);
    processor.dispose();
    document.body.replaceChildren();
  }
});
