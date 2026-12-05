import assert from "node:assert/strict";
import { test } from "node:test";
import { Catalog } from "@a2ui/web_core";
import { connectMessageProcessor } from "../dist/connect.js";

test("connects a configured processor and validates outbound messages", async () => {
  const originalConsoleError = console.error;
  const errors = [];
  const order = [];
  const received = [];
  const sent = [];
  console.error = (...args) => errors.push(args);

  try {
    const incoming = {
      version: "1.0",
      deleteSurface: { surfaceId: "main" },
    };
    const action = {
      version: "1.0",
      action: {
        name: "add_todo",
        surfaceId: "main",
        sourceComponentId: "add-button",
        timestamp: "2026-11-25T00:00:00Z",
        context: { title: "Test the connector" },
      },
    };
    const transport = {
      connect() {
        order.push("connect");
        return {
          messages: (async function* () {
            yield incoming;
          })(),
          send(message) {
            sent.push(message);
          },
          close() {},
        };
      },
    };
    const processor = {
      processMessages(message) {
        received.push(message);
      },
    };

    let outboundListener;
    const connected = connectMessageProcessor(transport, (listener) => {
      order.push("processor");
      outboundListener = listener;
      return processor;
    });

    const call = {
      version: "1.0",
      callAgentFunction: {
        surfaceId: "main",
        functionCallId: "direct-add",
        callFunction: {
          "@call": "addTodo",
          catalogId: "todo:commands",
          args: { title: "Transport task" },
        },
      },
    };
    const response = {
      version: "1.0",
      rendererFunctionResponse: {
        functionCallId: "stale-response",
        value: null,
      },
    };
    const error = {
      version: "1.0",
      error: {
        code: "EXPRESSION_ERROR",
        message: "renderer expression failed",
        functionCallId: "stale-response",
      },
    };
    for (const message of [action, call, response, error]) outboundListener(message);
    outboundListener({ version: "1.0", invalid: {} });
    await connected.done;

    assert.deepEqual(order, ["processor", "connect"]);
    assert.equal(connected.processor, processor);
    assert.deepEqual(received, [incoming]);
    assert.deepEqual(sent, [action, call, response, error]);
    assert.equal(errors.length, 1);
    assert.equal(errors[0][0], "A2UI outbound message error");
  } finally {
    console.error = originalConsoleError;
  }
});

test("registers runtime catalogs before processing messages", async () => {
  const order = [];
  const document = {
    $schema: "https://json-schema.org/draft/2020-12/schema",
    $id: "test:commands",
    protocolVersion: "1.0",
    catalogId: "test:commands",
    components: {},
    functions: {},
  };
  const connected = connectMessageProcessor(
    {
      connect() {
        return {
          catalogs: Promise.resolve([document]),
          messages: (async function* () {
            order.push("message");
            yield { version: "1.0", deleteSurface: { surfaceId: "main" } };
          })(),
          send() {},
          close() {},
        };
      },
    },
    () => ({
      addCatalog(catalog) {
        order.push(catalog.id);
      },
      processMessages() {},
    })
  );

  await connected.done;
  assert.deepEqual(order, ["test:commands", "message"]);
});

test("bootstrap deduplicates identical documents and preserves executable catalogs", async () => {
  const document = {
    $schema: "https://json-schema.org/draft/2020-12/schema",
    $id: "test:executable",
    protocolVersion: "1.0",
    catalogId: "test:executable",
    components: {},
    functions: {},
    $defs: { anyFunction: { oneOf: [] } },
  };
  const executable = Catalog.fromJson(document);
  let additions = 0;
  let processed = 0;
  const connected = connectMessageProcessor(
    {
      connect() {
        return {
          catalogs: Promise.resolve([document, document]),
          messages: (async function* () {
            yield { version: "1.0", deleteSurface: { surfaceId: "main" } };
          })(),
          send() {},
          close() {},
        };
      },
    },
    () => ({
      catalogs: [executable],
      addCatalog() {
        additions += 1;
      },
      processMessages() {
        processed += 1;
      },
    })
  );

  await connected.done;
  assert.equal(additions, 0);
  assert.equal(processed, 1);
  assert.equal(connected.processor.catalogs[0], executable);
});

test("bootstrap rejects conflicting catalog documents before surface messages", async () => {
  const document = {
    $schema: "https://json-schema.org/draft/2020-12/schema",
    $id: "test:conflict",
    protocolVersion: "1.0",
    catalogId: "test:conflict",
    components: {},
    functions: {},
    $defs: { anyFunction: { oneOf: [] } },
  };
  let processed = 0;
  let closed = false;
  const connected = connectMessageProcessor(
    {
      connect() {
        return {
          catalogs: Promise.resolve([document, { ...document, title: "Conflict" }]),
          messages: (async function* () {
            processed += 1;
            yield { version: "1.0", deleteSurface: { surfaceId: "main" } };
          })(),
          send() {},
          close() {
            closed = true;
          },
        };
      },
    },
    () => ({
      catalogs: [],
      addCatalog(catalog) {
        this.catalogs.push(catalog);
      },
      processMessages() {},
    })
  );

  await assert.rejects(connected.done, /conflicting documents/);
  assert.equal(processed, 0);
  assert.equal(closed, true);
});

test("rejects done and closes the transport when the transport stream fails", async () => {
  const failure = new Error("connection lost");
  let closed = false;
  const transport = {
    connect() {
      return {
        messages: new ReadableStream({
          start(controller) {
            controller.error(failure);
          },
        }),
        send() {},
        close() {
          closed = true;
        },
      };
    },
  };
  const connected = connectMessageProcessor(transport, () => ({
    processMessages() {},
  }));

  await assert.rejects(connected.done, failure);
  assert.equal(closed, true);
});

test("rejects done and closes the transport when the processor fails", async () => {
  const failure = new Error("processor failed");
  let closed = false;
  const connected = connectMessageProcessor(
    {
      connect() {
        return {
          messages: (async function* () {
            yield { version: "1.0" };
          })(),
          send() {},
          close() {
            closed = true;
          },
        };
      },
    },
    () => ({
      processMessages() {
        throw failure;
      },
    })
  );

  await assert.rejects(connected.done, failure);
  assert.equal(closed, true);
});
