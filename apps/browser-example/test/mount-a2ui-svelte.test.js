import assert from "node:assert/strict";
import { test } from "node:test";
import { createAgentMessageStream } from "@sdui/web";
import { document, target } from "../../../packages/a2ui-svelte-basic/test/dom.js";
import { settle } from "../../../packages/a2ui-svelte-basic/test/view-helpers.js";
import { mountSvelteA2ui } from "../src/mount-a2ui-svelte.ts";

const CATALOG_ID = "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json";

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
            event: { name: "add_todo", context: { title: { "@path": "/draft" } } },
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
  assert.equal(sent[0].action.name, "add_todo");
  assert.equal(sent[0].action.surfaceId, "mount.selected");
  assert.equal(sent[0].action.sourceComponentId, "root_i1");
  assert.deepEqual(sent[0].action.context, { title: "Learn A2UI" });

  stream.publish({
    version: "1.0",
    updateDataModel: { surfaceId: "mount.selected", path: "/draft", value: "Ship A2UI" },
  });
  await settle();
  assert.match(document.body.textContent, /Ship A2UI/);

  stream.publish({ version: "1.0", deleteSurface: { surfaceId: "mount.selected" } });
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
