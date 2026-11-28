import assert from "node:assert/strict";
import { test } from "node:test";
import { ComponentModel } from "@a2ui/web_core";
import { basicCatalog as officialBasicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import { flushSync } from "svelte";
import { Button } from "../dist/components/button.js";
import { Card } from "../dist/components/card.js";
import { Modal } from "../dist/components/modal.js";
import { Text } from "../dist/components/text.js";
import { document } from "./dom.js";
import {
  createTicket04Runtime,
  mountTicket04Surface,
} from "./fixtures/ticket-04-runtime.js";
import { settle } from "./view-helpers.js";

async function settleDialog() {
  await new Promise((resolve) => requestAnimationFrame(() => resolve()));
  await settle();
  await settle();
}

const rootModal = (content = "content") => ({
  id: "root",
  component: "Modal",
  trigger: "open",
  content,
  weight: 0,
  "@accessibility": {
    label: "Details dialog",
    description: "Inspect the current details",
    live: "polite",
  },
});

test("Modal emits its official Basic schema and requires both children", () => {
  const { catalogDocument } = createTicket04Runtime([Modal]);
  const official = officialBasicCatalog.toJson();
  assert.deepEqual(catalogDocument.components.Modal, official.components.Modal);
  assert.deepEqual(Modal.schema.parse({ trigger: "open", content: "details" }), {
    trigger: "open",
    content: "details",
  });
  assert.throws(() => Modal.schema.parse({ trigger: "open" }));
  assert.throws(() => Modal.schema.parse({ content: "details" }));
});

test("Modal manages children, focus, closing, and node identity", async (t) => {
  const { actions, catalog, cleanup, processor, surface } = await mountTicket04Surface(t, {
    components: [Modal, Button, Card, Text],
    dataModel: { content: "Initial body" },
    messages: [
      rootModal(),
      {
        id: "open",
        component: "Button",
        child: "openLabel",
        action: { event: { name: "open-trigger" } },
      },
      { id: "openLabel", component: "Text", text: "Open details" },
      { id: "content", component: "Card", child: "contentText" },
      { id: "contentText", component: "Text", text: { "@path": "/content" } },
      { id: "alternate", component: "Text", text: "Alternate body" },
    ],
  });

  assert.equal(document.querySelector("[role=dialog]"), null);
  const wrapper = document.querySelector("[data-a2ui-modal]");
  assert.equal(wrapper.style.getPropertyValue("--a2ui-weight"), "0");
  assert.equal(wrapper.getAttribute("aria-live"), "polite");
  let triggerButton = document.querySelector("[data-a2ui-modal-trigger] [data-slot=button]");
  assert.ok(triggerButton);
  const triggerPart = triggerButton.closest("[data-slot=dialog-trigger]");
  assert.ok(triggerPart);
  assert.equal(triggerPart.tagName, "SPAN");
  assert.equal(triggerPart.querySelectorAll("button").length, 1);

  triggerButton.click();
  assert.equal(actions.length, 1);
  await settleDialog();
  assert.equal(actions.length, 1);
  assert.equal(actions[0].name, "open-trigger");
  let dialog = document.querySelector("[role=dialog]");
  assert.ok(dialog);
  assert.equal(dialog.hasAttribute("data-a2ui-modal-content"), true);
  const title = document.getElementById(dialog.getAttribute("aria-labelledby"));
  const description = document.getElementById(dialog.getAttribute("aria-describedby"));
  assert.equal(title.textContent, "Details dialog");
  assert.equal(description.textContent, "Inspect the current details");
  assert.equal(dialog.textContent.includes("Initial body"), true);
  assert.equal(dialog.contains(document.activeElement), true);
  assert.equal(
    document.querySelector("[data-slot=dialog-close]").getAttribute("aria-label"),
    "Close dialog"
  );

  processor.processMessages({
    version: "1.0",
    updateDataModel: { surfaceId: "main", path: "/content", value: "Updated body" },
  });
  flushSync();
  await settle();
  assert.equal(dialog.textContent.includes("Updated body"), true);

  processor.processMessages({
    version: "1.0",
    updateComponents: { surfaceId: "main", components: [rootModal("alternate")] },
  });
  flushSync();
  await settle();
  assert.equal(document.querySelector("[role=dialog]"), dialog);
  assert.equal(dialog.textContent.includes("Alternate body"), true);

  dialog.dispatchEvent(
    new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true })
  );
  await settleDialog();
  assert.equal(document.querySelector("[role=dialog]"), null);
  assert.equal(document.activeElement, triggerButton);

  triggerButton.click();
  await settleDialog();
  document.querySelector("[data-slot=dialog-close]").click();
  await settleDialog();
  assert.equal(document.querySelector("[role=dialog]"), null);
  assert.equal(document.activeElement, triggerButton);

  triggerButton.click();
  await settleDialog();
  assert.ok(document.querySelector("[role=dialog]"));
  surface.componentsModel.removeComponent("root");
  surface.componentsModel.addComponent(
    new ComponentModel("root", "Modal", { trigger: "open", content: "content" }, catalog)
  );
  await settleDialog();
  assert.equal(document.querySelector("[role=dialog]"), null);
  const replacementTrigger = document.querySelector("[data-a2ui-modal-trigger] [data-slot=button]");
  assert.ok(replacementTrigger);
  assert.notEqual(replacementTrigger, triggerButton);
  triggerButton = replacementTrigger;

  triggerButton.click();
  await settleDialog();
  assert.ok(document.querySelector("[role=dialog]"));
  await cleanup();
  assert.equal(document.querySelector("[role=dialog]"), null);
  assert.equal(document.querySelector("[data-a2ui-modal]"), null);
});
