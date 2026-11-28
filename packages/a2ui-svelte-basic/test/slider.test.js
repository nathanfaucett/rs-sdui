import assert from "node:assert/strict";
import { test } from "node:test";
import { basicCatalog as officialBasicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import { flushSync } from "svelte";
import { Slider } from "../dist/components/slider.js";
import { document } from "./dom.js";
import {
  createTicket05Runtime,
  mountTicket05Surface,
  requiredFunction,
} from "./fixtures/ticket-05-runtime.js";
import { settle } from "./view-helpers.js";

function key(input, key) {
  input.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
  input.dispatchEvent(new KeyboardEvent("keyup", { key, bubbles: true, cancelable: true }));
  flushSync();
}

test("Slider emits its official Basic schema and validates steps", () => {
  const { catalogDocument } = createTicket05Runtime([Slider]);
  const official = officialBasicCatalog.toJson();
  assert.deepEqual(catalogDocument.components.Slider, official.components.Slider);

  assert.deepEqual(Slider.schema.parse({ value: 0, max: 1, steps: 4 }), {
    value: 0,
    min: 0,
    max: 1,
    steps: 4,
  });
  assert.deepEqual(Slider.schema.parse({ label: "Amount", value: 0.25, min: -1, max: 1 }), {
    label: "Amount",
    value: 0.25,
    min: -1,
    max: 1,
  });
  assert.throws(() => Slider.schema.parse({ value: 0 }));
  assert.throws(() => Slider.schema.parse({ value: 0, max: 1, steps: 0 }));
  assert.throws(() => Slider.schema.parse({ value: 0, max: 1, steps: 1.5 }));
});

test("Slider writes decimal numbers through keyboard interaction and honors bounds", async (t) => {
  const { actions, processor, surface } = await mountTicket05Surface(t, {
    components: [Slider],
    functions: [requiredFunction],
    dataModel: { amount: 0 },
    messages: [
      {
        id: "root",
        component: "Slider",
        label: "Amount",
        min: 0,
        max: 1,
        steps: 4,
        value: { "@path": "/amount" },
        "@accessibility": { label: "Decimal amount", description: "Quarter increments" },
        "@checks": [
          {
            condition: { "@call": "required", args: { value: { "@path": "/amount" } } },
            message: "Amount is required",
          },
        ],
      },
    ],
  });

  const input = document.querySelector("[data-a2ui-slider] [data-slot=slider-thumb-input]");
  const output = document.querySelector("[data-a2ui-slider] [data-slot=slider-value]");
  const description = document.querySelector("[data-a2ui-slider] [data-slot=field-description]");
  const error = document.querySelector("[data-a2ui-slider] [data-slot=field-error]");
  assert.ok(input);
  assert.equal(input.type, "range");
  assert.equal(input.min, "0");
  assert.equal(input.max, "1");
  assert.equal(input.step, "0.25");
  assert.equal(input.value, "0");
  assert.equal(input.getAttribute("aria-label"), "Decimal amount");
  assert.equal(input.getAttribute("aria-invalid"), "true");
  assert.ok(input.getAttribute("aria-describedby").includes(description.id));
  assert.ok(input.getAttribute("aria-describedby").includes(error.id));
  assert.equal(error.textContent, "Amount is required");
  assert.equal(output.textContent, "0");

  input.focus();
  assert.equal(document.activeElement, input);
  key(input, "ArrowRight");
  await settle();
  assert.equal(surface.dataModel.get("/amount"), 0.25);
  assert.equal(typeof surface.dataModel.get("/amount"), "number");
  assert.equal(input.value, "0.25");
  assert.equal(output.textContent, "0.25");
  assert.equal(document.querySelector("[data-slot=field-error]"), null);
  assert.equal(actions.length, 0);

  key(input, "End");
  await settle();
  assert.equal(surface.dataModel.get("/amount"), 1);
  key(input, "ArrowRight");
  await settle();
  assert.equal(surface.dataModel.get("/amount"), 1);
  key(input, "Home");
  await settle();
  assert.equal(surface.dataModel.get("/amount"), 0);
  key(input, "ArrowLeft");
  await settle();
  assert.equal(surface.dataModel.get("/amount"), 0);

  processor.processMessages({
    version: "1.0",
    updateDataModel: { surfaceId: "main", path: "/amount", value: 0.75 },
  });
  flushSync();
  await settle();
  assert.equal(input.value, "0.75");
  assert.equal(output.textContent, "0.75");
});

test("Slider literals stay read-only at zero", async (t) => {
  await mountTicket05Surface(t, {
    components: [Slider],
    messages: [
      { id: "root", component: "Slider", label: "Literal", value: 0, max: 1, steps: 4 },
    ],
  });

  const input = document.querySelector("[data-a2ui-slider] [data-slot=slider-thumb-input]");
  assert.equal(input.value, "0");
  assert.equal(input.getAttribute("aria-readonly"), "true");
  key(input, "ArrowRight");
  await settle();
  assert.equal(input.value, "0");
});
