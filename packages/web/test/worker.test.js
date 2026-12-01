import assert from "node:assert/strict";
import { test } from "node:test";
import { startApplicationWorker } from "../dist/worker.js";

const SURFACE_ID = "worker.mount";
const CATALOG_ID = "test:catalog";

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
    snapshot_messages() {
      calls.push(["snapshot"]);
      return JSON.stringify([surfaceMessage("snapshot")]);
    },
    async handle_action(input) {
      const action = JSON.parse(input);
      calls.push(["action", action]);
      return JSON.stringify([
        {
          version: "1.0",
          updateDataModel: { surfaceId: SURFACE_ID, path: "/value", value: "updated" },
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
  await waitFor(() => first.messages.length === 1);
  assert.deepEqual(calls.slice(0, 2), [["initialize"], ["initial", SURFACE_ID]]);
  assert.deepEqual(first.messages, [surfaceMessage("snapshot")]);

  const second = new MockPort();
  workerScope.onconnect({ ports: [second] });
  await waitFor(() => second.messages.length === 1);
  assert.deepEqual(second.messages, [surfaceMessage("snapshot")]);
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
  await waitFor(() => first.messages.length === 2 && second.messages.length === 2);

  const update = {
    version: "1.0",
    updateDataModel: { surfaceId: SURFACE_ID, path: "/value", value: "updated" },
  };
  assert.deepEqual(first.messages[1], update);
  assert.deepEqual(second.messages[1], update);
  assert.deepEqual(calls.at(-1), ["action", action]);
});
