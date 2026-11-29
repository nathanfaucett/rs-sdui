import assert from "node:assert/strict";
import { test } from "node:test";
import { ComponentModel } from "@a2ui/web_core";
import { basicCatalog as officialBasicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import { flushSync } from "svelte";
import { Tabs } from "../dist/components/tabs.js";
import { Text } from "../dist/components/text.js";
import { document } from "./dom.js";
import { createTicket04Runtime, mountTicket04Surface } from "./fixtures/ticket-04-runtime.js";
import { settle } from "./view-helpers.js";

const first = { title: { "@path": "/firstTitle" }, child: "first" };
const second = { title: "Second", child: "second" };
const third = { title: "Third", child: "third" };
const rootTabs = (tabs) => ({
  id: "root",
  component: "Tabs",
  tabs,
  weight: 0,
  "@accessibility": {
    label: "Workspace",
    description: "Project sections",
    live: "polite",
  },
});

function selectedTab() {
  const tabs = [...document.querySelectorAll("[role=tab]")];
  return tabs.find((tab) => tab.getAttribute("aria-selected") === "true");
}

test("Tabs emits its official Basic schema and validates nested tab entries", () => {
  const { catalogDocument } = createTicket04Runtime([Tabs]);
  const official = officialBasicCatalog.toJson();
  assert.deepEqual(catalogDocument.components.Tabs, official.components.Tabs);

  assert.deepEqual(Tabs.schema.parse({ tabs: [first] }), { tabs: [first] });
  assert.throws(() => Tabs.schema.parse({ tabs: [] }));
  assert.throws(() => Tabs.schema.parse({ tabs: [{ title: "Only title" }] }));
  assert.throws(() =>
    Tabs.schema.parse({ tabs: [{ title: "First", child: "first", extra: true }] })
  );
});

test("Tabs renders late children in the initially selected panel", async (t) => {
  const { processor } = await mountTicket04Surface(t, {
    components: [Tabs, Text],
    dataModel: { firstTitle: "First" },
    messages: [rootTabs([first, second])],
  });

  assert.equal(selectedTab().textContent, "First");
  const panel = document.querySelector("[role=tabpanel]");
  assert.ok(panel);
  assert.equal(panel.textContent.trim(), "");

  processor.processMessages({
    version: "1.0",
    updateComponents: {
      surfaceId: "main",
      components: [{ id: "first", component: "Text", text: "First late body" }],
    },
  });
  flushSync();
  await settle();
  assert.equal(selectedTab().textContent, "First");
  assert.equal(panel.isConnected, true);
  assert.equal(panel.textContent.trim(), "First late body");

  processor.processMessages({
    version: "1.0",
    updateComponents: {
      surfaceId: "main",
      components: [{ id: "second", component: "Text", text: "Second late body" }],
    },
  });
  flushSync();
  await settle();
  assert.equal(selectedTab().textContent, "First");
  assert.equal(panel.textContent.trim(), "First late body");
});

test("Tabs handles dynamic content, keyboard selection, and clamping", async (t) => {
  const { catalog, cleanup, processor, surface } = await mountTicket04Surface(t, {
    components: [Tabs, Text],
    dataModel: {
      firstTitle: "First",
      firstContent: "First body",
      secondContent: "Second body",
      thirdContent: "Third body",
    },
    messages: [
      rootTabs([first, second, third]),
      { id: "first", component: "Text", text: { "@path": "/firstContent" } },
      { id: "second", component: "Text", text: { "@path": "/secondContent" } },
      { id: "third", component: "Text", text: { "@path": "/thirdContent" } },
    ],
  });

  const tablist = document.querySelector("[role=tablist]");
  const wrapper = document.querySelector("[data-a2ui-tabs]");
  assert.ok(tablist);
  assert.equal(tablist.getAttribute("aria-label"), "Workspace");
  assert.equal(tablist.getAttribute("aria-description"), "Project sections");
  assert.equal(wrapper.getAttribute("aria-live"), "polite");
  assert.equal(wrapper.style.getPropertyValue("--a2ui-weight"), "0");
  assert.equal(selectedTab().textContent, "First");
  assert.equal(document.querySelector("[role=tabpanel]").textContent.trim(), "First body");

  let tabs = [...document.querySelectorAll("[role=tab]")];
  tabs[1].click();
  flushSync();
  await settle();
  assert.equal(selectedTab().textContent, "Second");
  assert.equal(document.querySelector("[role=tabpanel]").textContent.trim(), "Second body");

  tabs[1].dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true }));
  flushSync();
  await settle();
  assert.equal(selectedTab().textContent, "Third");
  assert.equal(document.activeElement, tabs[2]);
  tabs[2].dispatchEvent(new KeyboardEvent("keydown", { key: "Home", bubbles: true }));
  flushSync();
  await settle();
  assert.equal(selectedTab().textContent, "First");
  tabs[0].dispatchEvent(new KeyboardEvent("keydown", { key: "End", bubbles: true }));
  flushSync();
  await settle();
  assert.equal(selectedTab().textContent, "Third");

  processor.processMessages({
    version: "1.0",
    updateDataModel: { surfaceId: "main", path: "/firstTitle", value: "First renamed" },
  });
  processor.processMessages({
    version: "1.0",
    updateDataModel: { surfaceId: "main", path: "/thirdContent", value: "Third updated" },
  });
  flushSync();
  await settle();
  assert.equal(tabs[0].textContent, "First renamed");
  assert.equal(selectedTab().textContent, "Third");
  assert.equal(document.querySelector("[role=tabpanel]").textContent.trim(), "Third updated");

  processor.processMessages({
    version: "1.0",
    updateComponents: { surfaceId: "main", components: [rootTabs([first, second, third])] },
  });
  flushSync();
  await settle();
  assert.equal(selectedTab().textContent, "Third");

  processor.processMessages({
    version: "1.0",
    updateComponents: { surfaceId: "main", components: [rootTabs([first])] },
  });
  flushSync();
  await settle();
  tabs = [...document.querySelectorAll("[role=tab]")];
  assert.equal(tabs.length, 1);
  assert.equal(selectedTab().textContent, "First renamed");
  assert.equal(document.querySelector("[role=tabpanel]").textContent.trim(), "First body");

  processor.processMessages({
    version: "1.0",
    updateComponents: { surfaceId: "main", components: [rootTabs([first, second, third])] },
  });
  flushSync();
  await settle();
  assert.equal(selectedTab().textContent, "First renamed");

  tabs = [...document.querySelectorAll("[role=tab]")];
  tabs[1].click();
  flushSync();
  await settle();
  assert.equal(selectedTab().textContent, "Second");

  surface.componentsModel.removeComponent("root");
  surface.componentsModel.addComponent(
    new ComponentModel(
      "root",
      "Tabs",
      {
        tabs: [
          { title: "New first", child: "first" },
          { title: "New second", child: "second" },
        ],
      },
      catalog
    )
  );
  await settle();
  await settle();
  assert.equal(selectedTab().textContent, "New first");

  await cleanup();
  assert.equal(document.querySelector("[role=tablist]"), null);
});
