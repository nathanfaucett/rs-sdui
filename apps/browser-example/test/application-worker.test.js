import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { startApplicationWorker } from "@sdui/web/worker";
import init, * as application from "../src/pkg/browser.js";

const SURFACE_ID = "main";

class MockPort {
  messages = [];
  onmessage;
  onmessageerror;

  start() {}

  postMessage(message) {
    this.messages.push(message);
  }
}

async function waitFor(condition) {
  for (let attempt = 0; attempt < 100 && !condition(); attempt += 1) {
    await new Promise((resolve) => setTimeout(resolve, 10));
  }
  assert.ok(condition(), "worker condition was not reached");
}

test("real WASM worker startup preserves mount identity and the static application contract", async (t) => {
  const previousSelf = globalThis.self;
  const workerScope = {};
  globalThis.self = workerScope;
  t.after(() => {
    if (previousSelf === undefined) Reflect.deleteProperty(globalThis, "self");
    else globalThis.self = previousSelf;
  });

  const initialSurfaceIds = [];
  const initialMessages = [];
  // Trace initial output without replacing any wasm-pack implementation.
  const tracedApplication = new Proxy(application, {
    get(target, property, receiver) {
      if (property !== "initial_messages") return Reflect.get(target, property, receiver);
      return (surfaceId) => {
        const json = target.initial_messages(surfaceId);
        initialSurfaceIds.push(surfaceId);
        initialMessages.push(...JSON.parse(json));
        return json;
      };
    },
  });
  const moduleOrPath = await readFile(new URL("../src/pkg/browser_bg.wasm", import.meta.url));

  startApplicationWorker({
    application: tracedApplication,
    initialize: () => init({ module_or_path: moduleOrPath }),
    surfaceId: SURFACE_ID,
  });

  const first = new MockPort();
  workerScope.onconnect({ ports: [first] });
  await waitFor(() => first.messages.length === 1 && initialMessages.length === 1);

  assert.deepEqual(initialSurfaceIds, [SURFACE_ID]);
  const initial = initialMessages[0].createSurface;
  assert.equal(initial.surfaceId, SURFACE_ID);
  const firstSnapshot = first.messages[0].createSurface;
  assert.equal(firstSnapshot.surfaceId, SURFACE_ID);
  assert.deepEqual(firstSnapshot, initial);

  const addButton = initial.components.find(
    (component) => component.action?.event?.name === "add_todo"
  );
  assert.ok(addButton, "the generated tree contains the add action");
  assert.match(addButton.id, /^root\./);

  const second = new MockPort();
  workerScope.onconnect({ ports: [second] });
  await waitFor(() => second.messages.length === 1);
  assert.deepEqual(second.messages[0].createSurface, initial);

  first.onmessage({
    data: {
      version: "1.0",
      action: {
        name: "add_todo",
        surfaceId: SURFACE_ID,
        sourceComponentId: addButton.id,
        timestamp: "2026-12-01T00:00:00Z",
        context: { title: "Real WASM task" },
      },
    },
  });
  await waitFor(() => first.messages.length > 1 && second.messages.length > 1);

  const updates = first.messages.slice(1);
  assert.ok(updates.length > 0);
  assert.ok(updates.every((message) => message.version === "1.0" && message.updateDataModel));
  assert.ok(updates.every((message) => message.updateDataModel.surfaceId === SURFACE_ID));
  assert.ok(updates.every((message) => !("updateComponents" in message)));
  assert.ok(
    updates.some(
      (message) => message.updateDataModel.path === "/draft" && message.updateDataModel.value === ""
    )
  );
  assert.deepEqual(second.messages.slice(1), updates);

  const late = new MockPort();
  workerScope.onconnect({ ports: [late] });
  await waitFor(() => late.messages.length === 1);
  const lateSnapshot = late.messages[0].createSurface;
  assert.equal(lateSnapshot.surfaceId, SURFACE_ID);
  assert.deepEqual(lateSnapshot.components, initial.components);
  assert.deepEqual(lateSnapshot.dataModel.todos, [
    { id: 1, title: "Real WASM task", completed: false },
  ]);
});
