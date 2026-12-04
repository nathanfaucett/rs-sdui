import assert from "node:assert/strict";
import { test } from "node:test";
import { createAgentMessageStream } from "@sdui/web";
import { document, target } from "../../../packages/a2ui-svelte-basic/test/dom.js";
import { settle } from "../../../packages/a2ui-svelte-basic/test/view-helpers.js";
import { mountSvelteA2ui } from "../src/mount-a2ui-svelte.ts";

const CATALOG_ID = "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json";
const TODO_CATALOG_DOCUMENT = {
  $schema: "https://json-schema.org/draft/2020-12/schema",
  $id: "todo:commands",
  protocolVersion: "1.0",
  catalogId: "todo:commands",
  components: {},
  functions: {
    addTodo: {
      type: "object",
      description: "Adds one Todo with a non-empty title.",
      returnType: "void",
      properties: {
        "@call": { const: "addTodo" },
        catalogId: { type: "string" },
        args: {
          type: "object",
          properties: {
            title: { $ref: "common_types.json#/$defs/DynamicString" },
          },
          required: ["title"],
          additionalProperties: false,
        },
      },
      required: ["@call", "args"],
      unevaluatedProperties: false,
      allowedCallers: "rendererOrAgent",
    },
  },
  $defs: { anyFunction: { oneOf: [{ $ref: "#/functions/addTodo" }] } },
};

function todoSnapshot(title, surfaceId = "main") {
  return {
    version: "1.0",
    createSurface: {
      surfaceId,
      catalogId: CATALOG_ID,
      components: [
        { id: "root", component: "Column", children: ["root_i0", "root_i1"] },
        { id: "root_i0", component: "Text", text: { "@path": "/draft" } },
        {
          id: "root_i1",
          component: "Button",
          child: "root_i1_k5_child",
          action: {
            functionCall: {
              "@call": "addTodo",
              catalogId: "todo:commands",
              args: { title: { "@path": "/draft" } },
            },
          },
        },
        { id: "root_i1_k5_child", component: "Text", text: "Add task" },
      ],
      dataModel: { draft: title, todos: [], filter: "all", nextId: 1 },
    },
  };
}

function testTransport(stream, sent = []) {
  return {
    connect() {
      return {
        catalogs: Promise.resolve([TODO_CATALOG_DOCUMENT]),
        messages: stream.messages,
        send(message) {
          sent.push(message);
        },
        close() {
          stream.close();
        },
      };
    },
  };
}

test("Svelte mounts Todo messages, sends actions, updates, and cleans up deletion", async (t) => {
  const stream = createAgentMessageStream();
  const sent = [];
  const mounted = mountSvelteA2ui(target(), testTransport(stream, sent));
  t.after(async () => {
    mounted.connection.close();
    mounted.dispose();
    await mounted.done;
    document.body.replaceChildren();
  });

  stream.publish(todoSnapshot("Learn A2UI", "mount.selected"));
  await settle();
  assert.match(document.body.textContent, /Learn A2UI/);

  const button = document.querySelector("[data-a2ui-button] button");
  assert.ok(button);
  button.click();
  await settle();
  assert.equal(sent.length, 1);
  assert.equal(sent[0].version, "1.0");
  assert.equal(sent[0].callAgentFunction.surfaceId, "mount.selected");
  assert.equal(sent[0].callAgentFunction.functionCallId.length > 0, true);
  assert.equal("sourceComponentId" in sent[0].callAgentFunction, false);
  assert.deepEqual(sent[0].callAgentFunction.callFunction, {
    "@call": "addTodo",
    catalogId: "todo:commands",
    args: { title: "Learn A2UI" },
  });
  stream.publish({
    version: "1.0",
    agentFunctionResponse: {
      functionCallId: sent[0].callAgentFunction.functionCallId,
      value: null,
    },
  });
  await settle();

  const direct = mounted.processor.callAgentFunction(
    "mount.selected",
    {
      "@call": "addTodo",
      catalogId: "todo:commands",
      args: { title: "Ship A2UI" },
    },
    { functionCallId: "direct-add" }
  );
  assert.equal(sent.length, 2);
  assert.deepEqual(sent[1], {
    version: "1.0",
    callAgentFunction: {
      surfaceId: "mount.selected",
      functionCallId: "direct-add",
      callFunction: {
        "@call": "addTodo",
        catalogId: "todo:commands",
        args: { title: "Ship A2UI" },
      },
    },
  });
  stream.publish({
    version: "1.0",
    agentFunctionResponse: { functionCallId: "direct-add", value: null },
  });
  assert.equal(await direct, null);

  stream.publish({
    version: "1.0",
    updateDataModel: {
      surfaceId: "mount.selected",
      path: "/draft",
      value: "Ship A2UI",
    },
  });
  await settle();
  assert.match(document.body.textContent, /Ship A2UI/);

  const invalid = mounted.processor.callAgentFunction(
    "mount.selected",
    { "@call": "addTodo", catalogId: "todo:commands", args: { title: " " } },
    { functionCallId: "invalid-add" }
  );
  stream.publish({
    version: "1.0",
    agentFunctionResponse: {
      functionCallId: "invalid-add",
      error: {
        code: "EXECUTION_ERROR",
        message: "Enter a non-whitespace title",
      },
    },
  });
  await assert.rejects(invalid, (error) => {
    assert.equal(error.code, "EXECUTION_ERROR");
    assert.equal(error.functionCallId, "invalid-add");
    return true;
  });

  stream.publish({
    version: "1.0",
    deleteSurface: { surfaceId: "mount.selected" },
  });
  await settle();
  assert.equal(document.body.textContent.trim(), "");
});

test("reconnection retains offline UI until disposal and accepts a fresh full snapshot", async (t) => {
  const host = target();
  const firstStream = createAgentMessageStream();
  const first = mountSvelteA2ui(host, testTransport(firstStream));
  t.after(async () => {
    first.connection.close();
    first.dispose();
    await first.done;
  });
  firstStream.publish(todoSnapshot("Before reconnect"));
  await settle();
  assert.match(host.textContent, /Before reconnect/);

  first.connection.close();
  await first.done;
  assert.match(host.textContent, /Before reconnect/);
  first.dispose();
  assert.equal(host.textContent.trim(), "");

  const secondStream = createAgentMessageStream();
  const second = mountSvelteA2ui(host, testTransport(secondStream));
  t.after(async () => {
    second.connection.close();
    second.dispose();
    await second.done;
    document.body.replaceChildren();
  });
  secondStream.publish(todoSnapshot("After reconnect"));
  await settle();

  assert.doesNotMatch(host.textContent, /Before reconnect/);
  assert.match(host.textContent, /After reconnect/);
});
