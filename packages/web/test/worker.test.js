import assert from "node:assert/strict";
import { test } from "node:test";
import { startApplicationWorker } from "../dist/worker.js";

const SURFACE_ID = "worker.mount";
const CATALOG_ID = "test:catalog";
const CATALOGS = [
  {
    protocolVersion: "1.0",
    catalogId: CATALOG_ID,
    components: {},
    functions: {},
  },
];

class MockPort {
  messages = [];
  onmessage;
  onmessageerror;

  start() {}

  postMessage(message) {
    this.messages.push(message);
  }
}

function surfaceMessage(value) {
  return {
    version: "1.0",
    createSurface: {
      surfaceId: SURFACE_ID,
      catalogId: CATALOG_ID,
      components: [],
      dataModel: { value },
    },
  };
}

async function waitFor(condition) {
  for (let attempt = 0; attempt < 20 && !condition(); attempt += 1) {
    await new Promise((resolve) => setTimeout(resolve, 0));
  }
  assert.ok(condition(), "worker condition was not reached");
}

test("worker supplies mount identity before snapshots and serialized actions", async (t) => {
  const previousSelf = globalThis.self;
  const workerScope = {};
  globalThis.self = workerScope;
  t.after(() => {
    if (previousSelf === undefined) Reflect.deleteProperty(globalThis, "self");
    else globalThis.self = previousSelf;
  });

  const calls = [];
  let finishInitialization;
  const initialization = new Promise((resolve) => {
    finishInitialization = resolve;
  });
  const application = {
    initial_messages(surfaceId) {
      calls.push(["initial", surfaceId]);
      return JSON.stringify([surfaceMessage("initial")]);
    },
    catalog_documents() {
      calls.push(["catalogs"]);
      return JSON.stringify(CATALOGS);
    },
    snapshot_messages() {
      calls.push(["snapshot"]);
      return JSON.stringify([surfaceMessage("snapshot")]);
    },
    async handle_message(input) {
      const action = JSON.parse(input);
      calls.push(["message", action]);
      return JSON.stringify([
        {
          version: "1.0",
          updateDataModel: {
            surfaceId: SURFACE_ID,
            path: "/value",
            value: "updated",
          },
        },
      ]);
    },
  };

  startApplicationWorker({
    application,
    async initialize() {
      calls.push(["initialize"]);
      await initialization;
    },
    surfaceId: SURFACE_ID,
  });

  const first = new MockPort();
  workerScope.onconnect({ ports: [first] });
  await waitFor(() => calls.length === 1);
  assert.deepEqual(calls, [["initialize"]]);
  assert.equal(first.messages.length, 0);

  finishInitialization();
  await waitFor(() => first.messages.length === 2);
  assert.deepEqual(calls.slice(0, 2), [["initialize"], ["initial", SURFACE_ID]]);
  assert.deepEqual(first.messages, [CATALOGS, surfaceMessage("snapshot")]);

  const second = new MockPort();
  workerScope.onconnect({ ports: [second] });
  await waitFor(() => second.messages.length === 2);
  assert.deepEqual(second.messages, [CATALOGS, surfaceMessage("snapshot")]);
  assert.equal(calls.filter(([name]) => name === "initial").length, 1);

  const action = {
    version: "1.0",
    action: {
      name: "update",
      surfaceId: SURFACE_ID,
      sourceComponentId: "root_i0",
      timestamp: "2026-11-30T00:00:00Z",
      context: {},
    },
  };
  first.onmessage({ data: action });
  await waitFor(() => first.messages.length === 3 && second.messages.length === 3);

  const update = {
    version: "1.0",
    updateDataModel: {
      surfaceId: SURFACE_ID,
      path: "/value",
      value: "updated",
    },
  };
  assert.deepEqual(first.messages[2], update);
  assert.deepEqual(second.messages[2], update);
  assert.deepEqual(calls.at(-1), ["message", action]);
});

test("worker accepts the complete standard renderer message union in order", async (t) => {
  const previousSelf = globalThis.self;
  const workerScope = {};
  globalThis.self = workerScope;
  t.after(() => {
    if (previousSelf === undefined) Reflect.deleteProperty(globalThis, "self");
    else globalThis.self = previousSelf;
  });

  const received = [];
  const application = {
    initial_messages() {
      return JSON.stringify([surfaceMessage("initial")]);
    },
    catalog_documents() {
      return JSON.stringify(CATALOGS);
    },
    snapshot_messages() {
      return JSON.stringify([surfaceMessage("snapshot")]);
    },
    async handle_message(input) {
      received.push(JSON.parse(input));
      return JSON.stringify([]);
    },
  };
  startApplicationWorker({
    application,
    async initialize() {},
    surfaceId: SURFACE_ID,
  });
  const port = new MockPort();
  workerScope.onconnect({ ports: [port] });
  await waitFor(() => port.messages.length === 2);

  const messages = [
    {
      version: "1.0",
      callAgentFunction: {
        surfaceId: SURFACE_ID,
        functionCallId: "direct-add",
        callFunction: {
          "@call": "addTodo",
          catalogId: CATALOG_ID,
          args: { title: "Worker task" },
        },
      },
    },
    {
      version: "1.0",
      rendererFunctionResponse: {
        functionCallId: "stale-response",
        value: null,
      },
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
  for (const message of messages) port.onmessage({ data: message });
  await waitFor(() => received.length === messages.length);

  assert.deepEqual(received, messages);
  assert.equal("sourceComponentId" in received[0].callAgentFunction, false);
  assert.equal(port.messages.length, 2);
});
