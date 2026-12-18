import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { startApplicationWorker } from "@sdui/web/worker";
import init, * as application from "../src/pkg/shell/shell.js";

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

test("real WASM shell worker mounts Rust composition and synchronizes instances", async (t) => {
  const previousSelf = globalThis.self;
  const workerScope = {};
  globalThis.self = workerScope;
  t.after(() => {
    if (previousSelf === undefined) Reflect.deleteProperty(globalThis, "self");
    else globalThis.self = previousSelf;
  });

  const moduleOrPath = await readFile(new URL("../src/pkg/shell/shell_bg.wasm", import.meta.url));
  startApplicationWorker({
    application,
    initialize: () => init({ module_or_path: moduleOrPath }),
    surfaceId: "main",
  });

  const first = new MockPort();
  const second = new MockPort();
  workerScope.onconnect({ ports: [first] });
  await waitFor(() => first.messages.length === 2);
  workerScope.onconnect({ ports: [second] });
  await waitFor(() => second.messages.length === 2);

  assert.ok(first.messages[0].some((catalog) => catalog.catalogId === "browser:commands"));
  assert.ok(first.messages[0].some((catalog) => catalog.catalogId === "todo:commands"));
  assert.ok(first.messages[0].some((catalog) => catalog.components?.Container));
  assert.ok(first.messages[0].some((catalog) => catalog.components?.ApplicationHost));
  assert.ok(first.messages[0].some((catalog) => catalog.components?.Text));
  const initial = first.messages[1].createSurface;
  assert.equal(initial.surfaceId, "main");
  assert.equal(Object.keys(initial.dataModel.instances).length, 2);
  assert.equal(Object.keys(initial.dataModel.todos ?? {}).length, 0);
  const hosts = initial.components.filter((component) => component.component === "ApplicationHost");
  assert.equal(hosts.length, 2);
  assert.deepEqual(hosts[0].statusId, { "@path": "/instances/1/id" });
  assert.deepEqual(second.messages[1], first.messages[1]);

  first.onmessage({
    data: {
      version: "1.0",
      callAgentFunction: {
        surfaceId: "main",
        functionCallId: "add-third",
        callFunction: {
          "@call": "addInstance",
          catalogId: "browser:commands",
          args: {},
        },
      },
    },
  });
  await waitFor(() => first.messages.length > 2 && second.messages.length > 2);
  assert.deepEqual(second.messages.slice(2), first.messages.slice(2));
  assert.equal(first.messages.at(-1).agentFunctionResponse.functionCallId, "add-third");

  const late = new MockPort();
  workerScope.onconnect({ ports: [late] });
  await waitFor(() => late.messages.length === 2);
  const snapshot = late.messages[1].createSurface;
  assert.equal(Object.keys(snapshot.dataModel.instances).length, 3);
  assert.equal(snapshot.dataModel.instances["3"].id, "3");
  assert.equal(
    snapshot.components.filter((component) => component.component === "ApplicationHost").length,
    3
  );
});
