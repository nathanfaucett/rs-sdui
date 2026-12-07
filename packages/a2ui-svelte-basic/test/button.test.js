import assert from "node:assert/strict";
import { test } from "node:test";
import { basicCatalog as officialBasicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import { defineFunction } from "@sdui/a2ui-svelte/authoring";
import { flushSync } from "svelte";
import { z } from "zod";
import { Button } from "../dist/components/button.js";
import { Card } from "../dist/components/card.js";
import { Row } from "../dist/components/row.js";
import { Text } from "../dist/components/text.js";
import { document } from "./dom.js";
import {
  createTicket04Runtime,
  mountTicket04Surface,
  requiredFunction,
} from "./fixtures/ticket-04-runtime.js";
import { settle } from "./view-helpers.js";

test("Button emits its official Basic schema and applies canonical validation", () => {
  const { catalogDocument } = createTicket04Runtime([Button]);
  const official = officialBasicCatalog.toJson();
  assert.deepEqual(catalogDocument.components.Button, official.components.Button);

  assert.deepEqual(
    Button.schema.parse({
      child: "label",
      action: { event: { name: "save" } },
      "@checks": [{ condition: { "@call": "required" }, message: "Unavailable" }],
    }),
    {
      child: "label",
      action: { event: { name: "save" } },
      variant: "default",
      "@checks": [{ condition: { "@call": "required" }, message: "Unavailable" }],
    }
  );
  assert.throws(() =>
    Button.schema.parse({
      child: "label",
      action: { event: { name: "save" } },
      variant: "secondary",
    })
  );
  assert.throws(() => Button.schema.parse({ child: "label" }));
});

test("Button renders variants, children, weight, and accessibility overrides", async (t) => {
  const { processor } = await mountTicket04Surface(t, {
    components: [Row, Button, Card, Text],
    messages: [
      { id: "root", component: "Row", children: ["default", "primary", "borderless"] },
      {
        id: "default",
        component: "Button",
        child: "card",
        action: { event: { name: "default" } },
        weight: 0,
      },
      {
        id: "primary",
        component: "Button",
        child: "primaryLabel",
        action: { event: { name: "primary" } },
        variant: "primary",
        "@accessibility": {
          label: "Primary override",
          description: "Runs the primary action",
          live: "polite",
        },
      },
      {
        id: "borderless",
        component: "Button",
        child: "borderlessLabel",
        action: { event: { name: "borderless" } },
        variant: "borderless",
      },
      { id: "card", component: "Card", child: "cardText" },
      { id: "cardText", component: "Text", text: "Nested card content" },
      { id: "primaryLabel", component: "Text", text: "Visible primary" },
      { id: "borderlessLabel", component: "Text", text: "Borderless action" },
    ],
  });

  const wrappers = [...document.querySelectorAll("[data-a2ui-button]")];
  const buttons = wrappers.map((wrapper) => wrapper.querySelector("[data-slot=button]"));
  assert.equal(wrappers.length, 3);
  assert.deepEqual(
    buttons.map((button) => button.getAttribute("data-a2ui-variant")),
    ["default", "primary", "borderless"]
  );
  assert.ok(buttons[0].querySelector("[data-a2ui-card]"));
  assert.equal(buttons[0].textContent.trim(), "Nested card content");
  assert.equal(wrappers[0].hasAttribute("inert"), false);
  assert.equal(wrappers[0].style.getPropertyValue("--a2ui-weight"), "0");
  assert.equal(buttons[1].getAttribute("aria-label"), "Primary override");
  assert.equal(buttons[1].getAttribute("aria-description"), "Runs the primary action");
  assert.equal(wrappers[1].getAttribute("aria-live"), "polite");
  assert.match(buttons[2].className, /bg-transparent/);

  processor.processMessages({
    version: "1.0",
    updateComponents: {
      surfaceId: "main",
      components: [
        {
          id: "primary",
          component: "Button",
          child: "primaryLabel",
          action: { event: { name: "primary" } },
          variant: "primary",
          "@accessibility": { hidden: true },
        },
      ],
    },
  });
  flushSync();
  await settle();
  assert.equal(wrappers[1].hasAttribute("inert"), true);
  assert.equal(wrappers[0].hasAttribute("inert"), false);
});

test("Button checks control disabled state, errors, and one direct action dispatch", async (t) => {
  const { actions, processor } = await mountTicket04Surface(t, {
    components: [Button, Text],
    functions: [requiredFunction],
    dataModel: { enabled: false },
    messages: [
      {
        id: "root",
        component: "Button",
        child: "label",
        action: { event: { name: "save", context: { enabled: { "@path": "/enabled" } } } },
        "@checks": [
          {
            condition: { "@call": "required", args: { value: { "@path": "/enabled" } } },
            message: "Enable the action first",
          },
        ],
      },
      { id: "label", component: "Text", text: "Save" },
    ],
  });

  const button = document.querySelector("[data-slot=button]");
  assert.ok(button);
  assert.equal(button.disabled, true);
  assert.equal(button.getAttribute("aria-invalid"), "true");
  const errors = document.querySelector("[data-a2ui-button-errors]");
  assert.ok(errors);
  assert.equal(errors.textContent, "Enable the action first");
  assert.match(errors.className, /sr-only/);
  assert.equal(button.getAttribute("aria-errormessage"), errors.id);
  button.click();
  await settle();
  assert.equal(actions.length, 0);

  processor.processMessages({
    version: "1.0",
    updateDataModel: { surfaceId: "main", path: "/enabled", value: true },
  });
  flushSync();
  await settle();
  assert.equal(button.disabled, false);
  assert.equal(button.hasAttribute("aria-invalid"), false);
  assert.equal(document.querySelector("[data-a2ui-button-errors]"), null);

  button.click();
  assert.equal(actions.length, 1);
  assert.equal(actions[0].name, "save");
  assert.deepEqual(actions[0].context, { enabled: true });
  await settle();
  assert.equal(actions.length, 1);
});

test("Button handles action promises during user activation", async (t) => {
  let active = false;
  let currentPromise = Promise.resolve(true);
  const activations = [];
  const capture = defineFunction({
    name: "capture",
    schema: z.object({}),
    returnType: "boolean",
    execute: () => {
      activations.push(active);
      return currentPromise;
    },
  });
  const { actions, cleanup } = await mountTicket04Surface(t, {
    components: [Button, Text],
    functions: [capture],
    messages: [
      {
        id: "root",
        component: "Button",
        child: "label",
        action: { functionCall: { call: "capture" } },
      },
      { id: "label", component: "Text", text: "Run" },
    ],
  });

  let resolve = () => {};
  currentPromise = new Promise((accept) => {
    resolve = accept;
  });
  const button = document.querySelector("[data-slot=button]");
  assert.ok(button);
  button.focus();
  active = true;
  button.click();
  active = false;
  assert.deepEqual(activations, [true]);
  flushSync();
  assert.equal(button.hasAttribute("data-pending"), true);
  assert.equal(button.getAttribute("aria-busy"), "true");
  assert.equal(button.getAttribute("aria-disabled"), "true");
  assert.equal(document.activeElement, button);

  button.click();
  assert.deepEqual(activations, [true]);
  resolve(true);
  await settle();
  await settle();
  assert.equal(button.hasAttribute("data-pending"), false);

  currentPromise = Promise.reject(new Error("Expected action rejection"));
  active = true;
  button.click();
  active = false;
  await settle();
  await settle();
  assert.deepEqual(activations, [true, true]);
  assert.equal(button.hasAttribute("data-pending"), false);
  assert.equal(actions.length, 0);

  await cleanup();
  assert.equal(document.querySelector("[data-a2ui-button]"), null);
});
