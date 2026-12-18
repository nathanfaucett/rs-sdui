import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { startApplicationWorker } from "@sdui/web/worker";
import init, * as application from "../src/pkg/todo/todo.js";

const SURFACE_ID = "main";
const TODO_CATALOG_ID = "todo:commands";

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

function todoCall(id, name, args, surfaceId = SURFACE_ID) {
  return {
    version: "1.0",
    callAgentFunction: {
      surfaceId,
      functionCallId: id,
      callFunction: {
        "@call": name,
        catalogId: TODO_CATALOG_ID,
        args,
      },
    },
  };
}

function addTodoCall(id, title, surfaceId = SURFACE_ID) {
  return todoCall(id, "addTodo", { title }, surfaceId);
}

function responseMessages(port, start) {
  const messages = port.messages.slice(start);
  assert.ok(messages.length > 1);
  const updates = messages.slice(0, -1);
  const response = messages.at(-1);
  // A reactive command emits data updates and component updates, but no other
  // message kind.
  assert.ok(
    updates.every(
      (message) =>
        message.version === "1.0" && Boolean(message.updateDataModel || message.updateComponents)
    )
  );
  assert.ok(
    updates.every((message) => {
      const body = message.updateDataModel ?? message.updateComponents;
      return body?.surfaceId === SURFACE_ID;
    })
  );
  assert.equal(response.version, "1.0");
  assert.ok(response.agentFunctionResponse);
  return { updates, response: response.agentFunctionResponse };
}

test("real WASM worker runs every Todo command with snapshots and correlated errors", async (t) => {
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
  const moduleOrPath = await readFile(new URL("../src/pkg/todo/todo_bg.wasm", import.meta.url));

  startApplicationWorker({
    application: tracedApplication,
    initialize: () => init({ module_or_path: moduleOrPath }),
    surfaceId: SURFACE_ID,
  });

  const first = new MockPort();
  workerScope.onconnect({ ports: [first] });
  await waitFor(() => first.messages.length === 2 && initialMessages.length === 1);

  assert.deepEqual(initialSurfaceIds, [SURFACE_ID]);
  const initial = initialMessages[0].createSurface;
  assert.equal(initial.surfaceId, SURFACE_ID);
  const commands = first.messages[0].find((catalog) => catalog.catalogId === TODO_CATALOG_ID);
  assert.ok(commands.functions.addTodo);
  assert.ok(first.messages[0].some((catalog) => catalog.components?.Text));
  const firstSnapshot = first.messages[1].createSurface;
  assert.equal(firstSnapshot.surfaceId, SURFACE_ID);
  assert.deepEqual(firstSnapshot, initial);

  const addButton = initial.components.find(
    (component) => component.action?.functionCall?.["@call"] === "addTodo"
  );
  assert.ok(addButton, "the generated tree contains the addTodo function-call action");
  assert.match(addButton.id, /^root_/);
  assert.equal(addButton.action.functionCall.catalogId, TODO_CATALOG_ID);
  assert.deepEqual(addButton.action.functionCall.args, {
    title: { "@path": "/draft" },
  });
  // Task actions mount with their row, so the mount declares only the always
  // present commands.
  for (const name of ["addTodo", "setFilter"]) {
    assert.ok(
      initial.components.some((component) => component.action?.functionCall?.["@call"] === name),
      `the mount declares ${name}`
    );
  }
  for (const name of ["renameTodo", "toggleTodo", "deleteTodo", "clearCompleted"]) {
    assert.ok(commands.functions[name], `the catalog declares ${name}`);
  }
  assert.equal(
    initial.components.some((component) => component.action?.event),
    false
  );

  const second = new MockPort();
  workerScope.onconnect({ ports: [second] });
  await waitFor(() => second.messages.length === 2);
  assert.deepEqual(second.messages[1].createSurface, initial);

  async function execute(id, message) {
    const start = first.messages.length;
    const secondStart = second.messages.length;
    first.onmessage({ data: message });
    await waitFor(() => first.messages.length > start && second.messages.length > secondStart);
    const result = responseMessages(first, start);
    assert.equal(result.response.functionCallId, id);
    assert.equal(result.response.value, null);
    assert.deepEqual(second.messages.slice(secondStart), first.messages.slice(start));
    return result;
  }

  const fallback = await execute("fallback-add", {
    version: "1.0",
    callAgentFunction: {
      surfaceId: SURFACE_ID,
      functionCallId: "fallback-add",
      callFunction: {
        ...addButton.action.functionCall,
        args: { title: "  Real WASM task  " },
      },
    },
  });
  assert.ok(
    fallback.updates.some(
      (message) =>
        message.updateDataModel?.path === "/todos/1/title" &&
        message.updateDataModel.value === "Real WASM task"
    ),
    "the new task row binds its title"
  );
  assert.ok(
    fallback.updates.some((message) => message.updateDataModel?.path === "/summary/remainingText"),
    "the summary recalculates"
  );
  assert.ok(
    fallback.updates.some((message) => message.updateComponents),
    "the new task row mounts"
  );

  await execute("direct-add", addTodoCall("direct-add", "  Direct WASM task  "));
  for (const [id, name, args] of [
    ["rename", "renameTodo", { id: 2, title: "  Renamed WASM task  " }],
    ["toggle", "toggleTodo", { id: 1 }],
    ["add-for-delete", "addTodo", { title: "Delete WASM task" }],
    ["filter-completed", "setFilter", { filter: "completed" }],
    ["clear-completed", "clearCompleted", {}],
    ["filter-active", "setFilter", { filter: "active" }],
    ["delete", "deleteTodo", { id: 3 }],
  ]) {
    await execute(id, todoCall(id, name, args));
  }

  const late = new MockPort();
  workerScope.onconnect({ ports: [late] });
  await waitFor(() => late.messages.length === 2);
  const lateSnapshot = late.messages[1].createSurface;
  assert.equal(lateSnapshot.surfaceId, SURFACE_ID);
  // The live tree keeps only the active filter button and the mounted task row.
  assert.equal(
    lateSnapshot.components.filter(
      (component) => component.action?.functionCall?.["@call"] === "setFilter"
    ).length,
    3
  );
  assert.ok(
    lateSnapshot.components.some(
      (component) =>
        component.action?.functionCall?.["@call"] === "renameTodo" &&
        component.action.functionCall.args.id === 2
    ),
    "the task row mounts its own actions"
  );
  assert.deepEqual(Object.keys(lateSnapshot.dataModel.todos), ["2"]);
  assert.equal(lateSnapshot.dataModel.todos["2"].title, "Renamed WASM task");
  const unchangedDataModel = lateSnapshot.dataModel;

  const errors = [
    [
      "missing-title",
      {
        version: "1.0",
        callAgentFunction: {
          surfaceId: SURFACE_ID,
          functionCallId: "missing-title",
          callFunction: {
            "@call": "addTodo",
            catalogId: TODO_CATALOG_ID,
            args: {},
          },
        },
      },
      "INVALID_FUNCTION_CALL",
    ],
    ["empty-title", addTodoCall("empty-title", "  "), "EXECUTION_ERROR"],
    ["wrong-surface", addTodoCall("wrong-surface", "Other", "other"), "INVALID_FUNCTION_CALL"],
    [
      "unknown-function",
      {
        version: "1.0",
        callAgentFunction: {
          surfaceId: SURFACE_ID,
          functionCallId: "unknown-function",
          callFunction: {
            "@call": "missing",
            catalogId: TODO_CATALOG_ID,
            args: {},
          },
        },
      },
      "UNKNOWN_FUNCTION",
    ],
  ];
  for (const [id, message, code] of errors) {
    const start = first.messages.length;
    const secondStart = second.messages.length;
    first.onmessage({ data: message });
    await waitFor(
      () => first.messages.length === start + 1 && second.messages.length === secondStart + 1
    );
    const response = first.messages.at(-1).agentFunctionResponse;
    assert.equal(response.functionCallId, id);
    assert.equal(response.error.code, code);
    assert.equal("value" in response, false);
    assert.deepEqual(second.messages.at(-1), first.messages.at(-1));
  }

  const final = new MockPort();
  workerScope.onconnect({ ports: [final] });
  await waitFor(() => final.messages.length === 2);
  assert.deepEqual(final.messages[1].createSurface.dataModel, unchangedDataModel);

  const start = first.messages.length;
  first.onmessage({
    data: {
      version: "1.0",
      action: {
        name: "standard-event",
        surfaceId: SURFACE_ID,
        sourceComponentId: "root",
        timestamp: "2026-12-02T00:00:00Z",
        context: {},
      },
    },
  });
  first.onmessage({
    data: {
      version: "1.0",
      rendererFunctionResponse: {
        functionCallId: "stale-response",
        value: null,
      },
    },
  });
  first.onmessage({
    data: {
      version: "1.0",
      error: {
        code: "EXPRESSION_ERROR",
        message: "stale renderer error",
        functionCallId: "stale-response",
      },
    },
  });
  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.equal(first.messages.length, start);
  assert.deepEqual(final.messages[1].createSurface.dataModel, unchangedDataModel);
});
