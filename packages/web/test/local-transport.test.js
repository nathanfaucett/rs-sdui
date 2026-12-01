import assert from "node:assert/strict";
import { test } from "node:test";
import { LocalStreamTransport, TransportError } from "../dist/transport.js";

test("rejects the message stream when local action handling fails", async () => {
  const failure = new Error("action failed");
  const transport = new LocalStreamTransport({
    messages: [],
    handleAction() {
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
    handleAction() {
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
