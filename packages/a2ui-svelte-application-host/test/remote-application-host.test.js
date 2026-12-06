import assert from "node:assert/strict";
import { test } from "node:test";
import { Catalog, MessageProcessor } from "@a2ui/web_core";
import { DynamicString, defineCatalog, defineComponent } from "@sdui/a2ui-svelte/authoring";
import { emitCatalogJson } from "@sdui/a2ui-svelte/catalog-json";
import { createRuntimeCatalog } from "@sdui/a2ui-svelte/runtime-catalog";
import { connectMessageProcessor, LocalStreamTransport } from "@sdui/web";
import { flushSync, mount, unmount } from "svelte";
import { z } from "zod";
import {
  A2uiApplication,
  APPLICATION_HOST_CATALOG_ID,
  applicationHostCatalog,
  RemoteApplicationRegistry,
} from "../dist/index.js";
import { document, target } from "./dom.js";
import LabelView from "./fixtures/LabelView.svelte";

const Text = defineComponent({
  name: "Text",
  schema: z.object({ text: DynamicString }),
  view: LabelView,
});
const definition = defineCatalog({
  catalogId: "https://example.com/catalogs/remote-host-test.json",
  title: "Remote application host test",
  components: [Text],
});
const runtime = createRuntimeCatalog(emitCatalogJson(definition), definition);
const statusCatalog = Catalog.fromJson({
  protocolVersion: "1.0",
  catalogId: "test:status",
  title: "Status",
  components: {},
  functions: {
    setStatus: {
      type: "object",
      returnType: "void",
      properties: {
        "@call": { const: "setStatus" },
        catalogId: { type: "string" },
        args: {
          type: "object",
          properties: { status: { type: "string" } },
          required: ["status"],
          additionalProperties: false,
        },
      },
      required: ["@call", "args"],
      unevaluatedProperties: false,
    },
  },
});

function processor(outbound) {
  return new MessageProcessor([runtime, applicationHostCatalog, statusCatalog], undefined, {
    unifiedOutbound: true,
    outboundListener: (message) => outbound.push(message),
  });
}

function remoteMessage(surfaceId, label) {
  return {
    version: "1.0",
    createSurface: {
      surfaceId,
      catalogId: definition.catalogId,
      components: [{ id: "root", component: "Text", text: label }],
      dataModel: {},
    },
  };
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
          component: "ApplicationHost",
          "@catalogId": APPLICATION_HOST_CATALOG_ID,
          application: "todo",
          backend: { "@path": "/backend" },
          session: { "@path": "/session" },
          online: { "@path": "/online" },
          targetSurfaceId: "remote-main",
          statusCall: {
            "@call": "setStatus",
            catalogId: "test:status",
            args: { status: "" },
          },
        },
      ],
      dataModel: { backend: "fake", session: "shared", online: true },
    },
  };
}

async function settle() {
  await new Promise((resolve) => setTimeout(resolve, 0));
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

test("remote hosts isolate processors, reconcile connections, and emit standard status calls", async () => {
  const outbound = [];
  const sessions = [];
  const registry = new RemoteApplicationRegistry();
  const connect = (config) => {
    const mounted = connectMessageProcessor(
      new LocalStreamTransport({
        messages: [remoteMessage(config.surfaceId, `${config.application}:${config.session}`)],
        handleMessage: () => [],
      }),
      (outboundListener) =>
        new MessageProcessor([runtime, applicationHostCatalog], undefined, {
          unifiedOutbound: true,
          outboundListener,
        })
    );
    const session = { config, ...mounted, closed: false };
    const close = mounted.connection.close.bind(mounted.connection);
    mounted.connection.close = () => {
      session.closed = true;
      close();
    };
    sessions.push(session);
    return mounted;
  };
  registry.register("fake", connect);
  registry.register("other", connect);

  const parent = processor(outbound);
  const app = mount(A2uiApplication, {
    target: target(),
    props: {
      processor: parent,
      surfaceId: "main",
      remoteApplications: registry,
    },
  });

  try {
    parent.processMessages(parentMessage());
    await settle();
    assert.equal(sessions.length, 1);
    assert.deepEqual(sessions[0].config, {
      application: "todo",
      backend: "fake",
      session: "shared",
      surfaceId: "remote-main",
    });
    assert.equal(document.querySelector("[data-label]").textContent, "todo:shared");

    assert.ok(
      outbound.some(
        (message) =>
          message.callAgentFunction?.callFunction["@call"] === "setStatus" &&
          message.callAgentFunction.callFunction.args.status === "connected"
      )
    );

    parent.processMessages({
      version: "1.0",
      updateDataModel: {
        surfaceId: "main",
        path: "/session",
        value: "independent",
      },
    });
    await settle();
    assert.equal(sessions.length, 2);
    assert.equal(sessions[0].closed, true);
    assert.equal(document.querySelector("[data-label]").textContent, "todo:independent");

    parent.processMessages({
      version: "1.0",
      updateDataModel: { surfaceId: "main", path: "/backend", value: "other" },
    });
    await settle();
    assert.equal(sessions.length, 3);
    assert.equal(sessions[1].closed, true);
    assert.equal(sessions[2].config.backend, "other");

    parent.processMessages({
      version: "1.0",
      updateDataModel: { surfaceId: "main", path: "/online", value: false },
    });
    await settle();
    assert.equal(sessions.length, 3);
    assert.equal(sessions[2].closed, true);
    assert.equal(document.querySelector("[data-label]"), null);
    assert.ok(document.querySelector("[data-application-host-placeholder]"));
    assert.ok(
      outbound.some(
        (message) =>
          message.callAgentFunction?.callFunction["@call"] === "setStatus" &&
          message.callAgentFunction.callFunction.args.status === "offline"
      )
    );

    parent.processMessages({
      version: "1.0",
      updateDataModel: { surfaceId: "main", path: "/online", value: true },
    });
    await settle();
    assert.equal(sessions.length, 4);
    assert.equal(document.querySelector("[data-label]").textContent, "todo:independent");
  } finally {
    await unmount(app);
    parent.dispose();
    for (const session of sessions) session.connection.close();
    document.body.replaceChildren();
  }
});
