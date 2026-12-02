import assert from "node:assert/strict";
import { test } from "node:test";
import { LocalStreamTransport, TransportError } from "../dist/transport.js";

test("rejects the message stream when local action handling fails", async () => {
  const failure = new Error("action failed");
  const transport = new LocalStreamTransport({
    messages: [],
    handleMessage() {
      throw failure;
    },
  });
  const connection = transport.connect();
  const done = (async () => {
    for await (const _message of connection.messages) {
      // No messages are expected.
    }
  })();

  connection.send({ action: { name: "test" } });

  await assert.rejects(done, (error) => {
    assert.ok(error instanceof TransportError);
    assert.equal(error.transport, "local");
    assert.equal(error.operation, "send");
    assert.equal(error.cause, failure);
    return true;
  });
});

test("replay uses the identity from the standard created surface", async () => {
  const initial = {
    version: "1.0",
    createSurface: {
      surfaceId: "local.mount",
      catalogId: "test:catalog",
      components: [],
      dataModel: {},
    },
  };
  const transport = new LocalStreamTransport({
    messages: [initial],
    handleMessage() {
      return [];
    },
  });
  const connection = transport.connect();
  const received = [];
  const done = (async () => {
    for await (const message of connection.messages) received.push(message);
  })();

  for (let attempt = 0; attempt < 20 && received.length < 1; attempt += 1) {
    await new Promise((resolve) => setTimeout(resolve, 0));
  }
  assert.equal(received.length, 1);
  await transport.replay();
  for (let attempt = 0; attempt < 20 && received.length < 3; attempt += 1) {
    await new Promise((resolve) => setTimeout(resolve, 0));
  }
  connection.close();
  await done;

  assert.deepEqual(received, [
    initial,
    { version: "1.0", deleteSurface: { surfaceId: "local.mount" } },
    initial,
  ]);
});

test("local transport forwards the complete standard renderer message union", () => {
  const received = [];
  const transport = new LocalStreamTransport({
    messages: [],
    handleMessage(message) {
      received.push(message);
      return [];
    },
  });
  const connection = transport.connect();
  const messages = [
    {
      version: "1.0",
      callAgentFunction: {
        surfaceId: "local.mount",
        functionCallId: "direct-add",
        callFunction: {
          "@call": "addTodo",
          catalogId: "todo:commands",
          args: { title: "Local task" },
        },
      },
    },
    {
      version: "1.0",
      rendererFunctionResponse: { functionCallId: "stale-response", value: null },
    },
    {
      version: "1.0",
      error: {
        code: "EXPRESSION_ERROR",
        message: "renderer expression failed",
        functionCallId: "stale-response",
      },
    },
  ];

  for (const message of messages) connection.send(message);

  assert.deepEqual(received, messages);
});
