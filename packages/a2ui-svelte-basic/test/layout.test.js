import assert from "node:assert/strict";
import { test } from "node:test";
import { MessageProcessor } from "@a2ui/web_core";
import { A2uiSurface } from "@sdui/a2ui-svelte";
import { flushSync, mount, unmount } from "svelte";
import { basicCatalog, CATALOG_ID } from "../dist/index.js";
import { document, target } from "./dom.js";

function mountBasicSurface(t, components, dataModel = {}) {
  const processor = new MessageProcessor([basicCatalog]);
  processor.processMessages({
    version: "1.0",
    createSurface: {
      surfaceId: "main",
      catalogId: CATALOG_ID,
      components,
      dataModel,
    },
  });
  const surface = processor.getSurface("main");
  assert.ok(surface);
  const app = mount(A2uiSurface, { target: target(), props: { surface } });
  flushSync();
  t.after(async () => {
    await unmount(app);
    processor.dispose();
    document.body.replaceChildren();
  });
  return { processor, surface };
}

function replaceRoot(processor, component) {
  processor.processMessages({
    version: "1.0",
    updateComponents: {
      surfaceId: "main",
      components: [{ id: "root", ...component }],
    },
  });
  flushSync();
}

const justifyClasses = {
  start: "justify-start",
  center: "justify-center",
  end: "justify-end",
  spaceBetween: "justify-between",
  spaceAround: "justify-around",
  spaceEvenly: "justify-evenly",
  stretch: "justify-stretch",
};
const alignClasses = {
  start: "items-start",
  center: "items-center",
  end: "items-end",
  stretch: "items-stretch",
};

test("Row renders static children and every distribution, alignment, and weight", async (t) => {
  const { processor } = mountBasicSurface(t, [
    {
      id: "root",
      component: "Row",
      children: ["first", "second"],
      weight: 0,
      "@accessibility": {
        label: "Actions",
        description: "Two actions",
        live: "polite",
      },
    },
    { id: "first", component: "Text", text: "First", weight: 0 },
    { id: "second", component: "Text", text: "Second", weight: 2 },
  ]);
  const row = document.querySelector("[data-a2ui-row]");
  assert.ok(row);
  assert.match(row.className, /flex-row/);
  assert.match(row.className, /flex-wrap/);
  assert.match(row.className, /gap-4/);
  assert.match(row.className, /justify-start/);
  assert.match(row.className, /items-stretch/);
  assert.match(row.className, /grow-/);
  assert.equal(row.style.getPropertyValue("--a2ui-weight"), "0");
  assert.equal(row.getAttribute("role"), "group");
  assert.equal(row.getAttribute("aria-label"), "Actions");
  assert.equal(row.getAttribute("aria-description"), "Two actions");
  assert.equal(row.getAttribute("aria-live"), "polite");
  assert.deepEqual(
    [...document.querySelectorAll("[data-a2ui-text]")].map((element) => element.textContent),
    ["First", "Second"]
  );
  assert.deepEqual(
    [...document.querySelectorAll("[data-a2ui-text]")].map((element) =>
      element.style.getPropertyValue("--a2ui-weight")
    ),
    ["0", "2"]
  );

  for (const [justify, className] of Object.entries(justifyClasses)) {
    replaceRoot(processor, {
      component: "Row",
      children: ["first", "second"],
      justify,
    });
    assert.match(document.querySelector("[data-a2ui-row]").className, new RegExp(className));
  }
  for (const [align, className] of Object.entries(alignClasses)) {
    replaceRoot(processor, {
      component: "Row",
      children: ["first", "second"],
      align,
    });
    assert.match(document.querySelector("[data-a2ui-row]").className, new RegExp(className));
  }
});

test("Column renders every distribution and alignment plus shared hidden state", async (t) => {
  const { processor } = mountBasicSurface(t, [
    {
      id: "root",
      component: "Column",
      children: ["first"],
      weight: 3,
      "@accessibility": { label: "Details" },
    },
    { id: "first", component: "Text", text: "First" },
  ]);
  const column = document.querySelector("[data-a2ui-column]");
  assert.ok(column);
  assert.match(column.className, /flex-col/);
  assert.match(column.className, /w-full/);
  assert.equal(column.style.getPropertyValue("--a2ui-weight"), "3");
  assert.equal(column.getAttribute("role"), "group");

  for (const [justify, className] of Object.entries(justifyClasses)) {
    replaceRoot(processor, {
      component: "Column",
      children: ["first"],
      justify,
    });
    assert.match(document.querySelector("[data-a2ui-column]").className, new RegExp(className));
  }
  for (const [align, className] of Object.entries(alignClasses)) {
    replaceRoot(processor, { component: "Column", children: ["first"], align });
    assert.match(document.querySelector("[data-a2ui-column]").className, new RegExp(className));
  }

  replaceRoot(processor, {
    component: "Column",
    children: ["first"],
    "@accessibility": { hidden: true, live: "assertive" },
  });
  const hidden = document.querySelector("[data-a2ui-column]");
  assert.equal(hidden.hidden, true);
  assert.equal(hidden.hasAttribute("inert"), true);
  assert.equal(hidden.hasAttribute("aria-hidden"), false);
  assert.equal(hidden.getAttribute("aria-live"), "assertive");
});

test("List renders both axes and adds a missing child without an empty placeholder", async (t) => {
  const { processor } = mountBasicSurface(t, [
    {
      id: "root",
      component: "List",
      children: ["a", "late", "b"],
      direction: "horizontal",
      align: "center",
      weight: 2,
      "@accessibility": { label: "Items", description: "Progressive items" },
    },
    { id: "a", component: "Text", text: "A" },
    { id: "b", component: "Text", text: "B" },
  ]);
  const list = document.querySelector("[data-a2ui-list]");
  assert.ok(list);
  assert.equal(list.getAttribute("role"), "list");
  assert.equal(list.getAttribute("aria-label"), "Items");
  assert.equal(list.getAttribute("aria-description"), "Progressive items");
  assert.match(list.className, /flex-row/);
  assert.match(list.className, /overflow-x-auto/);
  assert.match(list.className, /items-center/);
  assert.equal(list.style.getPropertyValue("--a2ui-weight"), "2");
  assert.equal(document.querySelectorAll("[role=listitem]").length, 2);
  assert.deepEqual(
    [...document.querySelectorAll("[data-a2ui-text]")].map((element) => element.textContent),
    ["A", "B"]
  );

  processor.processMessages({
    version: "1.0",
    updateComponents: {
      surfaceId: "main",
      components: [{ id: "late", component: "Text", text: "Late" }],
    },
  });
  flushSync();
  assert.equal(document.querySelectorAll("[role=listitem]").length, 3);
  assert.deepEqual(
    [...document.querySelectorAll("[data-a2ui-text]")].map((element) => element.textContent),
    ["A", "Late", "B"]
  );

  const directions = {
    vertical: ["flex-col", "overflow-y-auto"],
    horizontal: ["flex-row", "overflow-x-auto"],
  };
  for (const [direction, classes] of Object.entries(directions)) {
    replaceRoot(processor, {
      component: "List",
      children: ["a", "late", "b"],
      direction,
    });
    for (const className of classes) {
      assert.match(document.querySelector("[data-a2ui-list]").className, new RegExp(className));
    }
  }
  for (const [align, className] of Object.entries(alignClasses)) {
    replaceRoot(processor, {
      component: "List",
      children: ["a", "late", "b"],
      align,
    });
    assert.match(document.querySelector("[data-a2ui-list]").className, new RegExp(className));
  }
});

test("List expands template children with relative paths and live empty arrays", async (t) => {
  const { processor } = mountBasicSurface(
    t,
    [
      {
        id: "root",
        component: "List",
        children: { componentId: "item", path: "/items" },
      },
      { id: "item", component: "Text", text: { "@path": "label" } },
    ],
    { items: [{ label: "A" }, { label: "B" }] }
  );
  const labels = () =>
    [...document.querySelectorAll("[data-a2ui-text]")].map((element) => element.textContent);
  assert.deepEqual(labels(), ["A", "B"]);
  assert.equal(document.querySelectorAll("[role=listitem]").length, 2);

  processor.processMessages({
    version: "1.0",
    updateDataModel: {
      surfaceId: "main",
      path: "/items",
      value: [{ label: "Only" }],
    },
  });
  flushSync();
  assert.deepEqual(labels(), ["Only"]);
  assert.equal(document.querySelectorAll("[role=listitem]").length, 1);

  processor.processMessages({
    version: "1.0",
    updateDataModel: { surfaceId: "main", path: "/items", value: [] },
  });
  flushSync();
  assert.deepEqual(labels(), []);
  assert.equal(document.querySelectorAll("[role=listitem]").length, 0);

  processor.processMessages({
    version: "1.0",
    updateDataModel: {
      surfaceId: "main",
      path: "/items",
      value: [{ label: "New" }],
    },
  });
  flushSync();
  assert.deepEqual(labels(), ["New"]);
  assert.equal(document.querySelectorAll("[role=listitem]").length, 1);
});
