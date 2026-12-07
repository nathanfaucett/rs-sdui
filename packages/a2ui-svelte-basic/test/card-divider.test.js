import assert from "node:assert/strict";
import { test } from "node:test";
import { MessageProcessor } from "@a2ui/web_core";
import { A2uiSurface } from "@sdui/a2ui-svelte";
import { flushSync, mount, unmount } from "svelte";
import DividerView from "../dist/components/DividerView.svelte";
import { basicCatalog, CATALOG_ID } from "../dist/index.js";
import { document, target } from "./dom.js";
import ViewHarness from "./fixtures/ViewHarness.svelte";
import { mountView } from "./view-helpers.js";

test("Card renders one progressive child and keeps nested cards distinct", async (t) => {
  const processor = new MessageProcessor([basicCatalog]);
  processor.processMessages({
    version: "1.0",
    createSurface: {
      surfaceId: "main",
      catalogId: CATALOG_ID,
      components: [
        {
          id: "root",
          component: "Card",
          child: "inner",
          weight: 0,
          "@accessibility": { label: "Outer card", description: "Nested content", live: "polite" },
        },
        { id: "inner", component: "Card", child: "content", weight: 1 },
      ],
      dataModel: { message: "Before" },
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

  const cards = document.querySelectorAll("[data-a2ui-card]");
  assert.equal(cards.length, 2);
  assert.equal(document.querySelector("[data-a2ui-text]"), null);
  for (const card of cards) {
    assert.match(card.className, /border/);
    assert.match(card.className, /rounded-xl/);
    assert.match(card.className, /p-6/);
    assert.match(card.className, /bg-card/);
  }
  assert.equal(cards[0].getAttribute("role"), "region");
  assert.equal(cards[0].getAttribute("aria-label"), "Outer card");
  assert.equal(cards[0].getAttribute("aria-description"), "Nested content");
  assert.equal(cards[0].getAttribute("aria-live"), "polite");
  assert.equal(cards[0].style.getPropertyValue("--a2ui-weight"), "0");

  processor.processMessages({
    version: "1.0",
    updateComponents: {
      surfaceId: "main",
      components: [{ id: "content", component: "Text", text: { "@path": "/message" } }],
    },
  });
  flushSync();
  assert.equal(document.querySelector("[data-a2ui-text]").textContent, "Before");

  processor.processMessages({
    version: "1.0",
    updateDataModel: { surfaceId: "main", path: "/message", value: "After" },
  });
  flushSync();
  assert.equal(document.querySelector("[data-a2ui-text]").textContent, "After");
});

test("Divider renders both accessible axes without adding keyboard focus", async (t) => {
  const app = await mountView(t, ViewHarness, {
    view: DividerView,
    props: {
      axis: "horizontal",
      weight: 0,
      accessibility: { label: "Section break", description: "Between sections", live: "polite" },
    },
  });
  const wrapper = document.querySelector("[data-a2ui-divider]");
  const separator = wrapper.querySelector("[data-slot=separator]");
  assert.ok(separator);
  assert.equal(separator.getAttribute("role"), "separator");
  assert.equal(separator.getAttribute("aria-orientation"), "horizontal");
  assert.equal(separator.getAttribute("aria-label"), "Section break");
  assert.equal(separator.getAttribute("aria-description"), "Between sections");
  assert.equal(separator.hasAttribute("tabindex"), false);
  assert.match(separator.className, /h-px/);
  assert.match(separator.className, /w-full/);
  assert.match(separator.className, /bg-border/);
  assert.equal(wrapper.style.getPropertyValue("--a2ui-weight"), "0");
  assert.equal(wrapper.getAttribute("aria-live"), "polite");

  app.update({ axis: "vertical", weight: 2, accessibility: { hidden: true } });
  flushSync();
  assert.equal(separator.getAttribute("aria-orientation"), "vertical");
  assert.match(separator.className, /h-full/);
  assert.match(separator.className, /w-px/);
  assert.match(wrapper.className, /self-stretch/);
  assert.equal(wrapper.style.getPropertyValue("--a2ui-weight"), "2");
  assert.equal(wrapper.hidden, true);
  assert.equal(wrapper.hasAttribute("inert"), true);
});
