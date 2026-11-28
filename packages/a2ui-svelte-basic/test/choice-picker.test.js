import assert from "node:assert/strict";
import { test } from "node:test";
import { basicCatalog as officialBasicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import { flushSync } from "svelte";
import { ChoicePicker } from "../dist/components/choice-picker.js";
import { document } from "./dom.js";
import {
  createTicket05Runtime,
  mountTicket05Surface,
  requiredFunction,
} from "./fixtures/ticket-05-runtime.js";
import { settle } from "./view-helpers.js";

const options = [
  { label: "Alpha", value: "alpha" },
  { label: "Beta", value: "beta" },
  { label: "Alphabet", value: "alphabet" },
];

function change(input, value) {
  input.value = value;
  input.dispatchEvent(new Event("input", { bubbles: true }));
  flushSync();
}

function picker(overrides = {}) {
  return {
    id: "root",
    component: "ChoicePicker",
    label: "Letters",
    options,
    value: { "@path": "/selected" },
    ...overrides,
  };
}

test("ChoicePicker emits its official Basic schema and applies canonical defaults", () => {
  const { catalogDocument } = createTicket05Runtime([ChoicePicker]);
  const official = officialBasicCatalog.toJson();
  assert.deepEqual(catalogDocument.components.ChoicePicker, official.components.ChoicePicker);

  assert.deepEqual(ChoicePicker.schema.parse({ options, value: [] }), {
    options,
    value: [],
    variant: "mutuallyExclusive",
    displayStyle: "checkbox",
    filterable: false,
  });
  assert.deepEqual(
    ChoicePicker.schema.parse({
      options,
      value: ["alpha"],
      variant: "multipleSelection",
      displayStyle: "chips",
      filterable: true,
    }),
    {
      options,
      value: ["alpha"],
      variant: "multipleSelection",
      displayStyle: "chips",
      filterable: true,
    }
  );
  assert.throws(() => ChoicePicker.schema.parse({ options: [], value: "alpha" }));
  assert.throws(() =>
    ChoicePicker.schema.parse({ options: [{ label: "Alpha", value: "a", extra: true }], value: [] })
  );
  assert.throws(() => ChoicePicker.schema.parse({ options, value: [], variant: "single" }));
});

test("exclusive checkbox choices write arrays and support radio keyboard flow", async (t) => {
  const { actions, processor, surface } = await mountTicket05Surface(t, {
    components: [ChoicePicker],
    functions: [requiredFunction],
    dataModel: { selected: [] },
    messages: [
      picker({
        "@accessibility": { label: "Choose one letter", description: "Exclusive choices" },
        "@checks": [
          {
            condition: { "@call": "required", args: { value: { "@path": "/selected" } } },
            message: "Choose a letter",
          },
        ],
      }),
    ],
  });

  const group = document.querySelector("[data-a2ui-choice-group]");
  const error = document.querySelector("[data-slot=field-error]");
  assert.equal(group.getAttribute("role"), "radiogroup");
  assert.equal(group.getAttribute("aria-label"), "Choose one letter");
  assert.equal(group.getAttribute("aria-invalid"), "true");
  assert.equal(group.getAttribute("aria-errormessage"), error.id);
  assert.equal(error.textContent, "Choose a letter");
  const radios = [...document.querySelectorAll("[role=radio]")];
  assert.deepEqual(
    radios.map((radio) => radio.getAttribute("aria-checked")),
    ["false", "false", "false"]
  );

  radios[0].click();
  flushSync();
  await settle();
  assert.deepEqual(surface.dataModel.get("/selected"), ["alpha"]);
  assert.equal(document.querySelector("[data-slot=field-error]"), null);
  assert.equal(actions.length, 0);

  radios[1].click();
  flushSync();
  await settle();
  assert.deepEqual(surface.dataModel.get("/selected"), ["beta"]);
  assert.deepEqual(
    radios.map((radio) => radio.getAttribute("aria-checked")),
    ["false", "true", "false"]
  );

  radios[1].dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true }));
  flushSync();
  await settle();
  assert.deepEqual(surface.dataModel.get("/selected"), ["alphabet"]);
  assert.equal(document.activeElement, radios[2]);

  processor.processMessages({
    version: "1.0",
    updateDataModel: { surfaceId: "main", path: "/selected", value: [] },
  });
  flushSync();
  await settle();
  assert.deepEqual(
    radios.map((radio) => radio.getAttribute("aria-checked")),
    ["false", "false", "false"]
  );
  assert.equal(actions.length, 0);
});

test("exclusive chips can deselect to an empty array and never select two values", async (t) => {
  const { surface } = await mountTicket05Surface(t, {
    components: [ChoicePicker],
    dataModel: { selected: ["alpha"] },
    messages: [picker({ displayStyle: "chips" })],
  });

  const chips = [...document.querySelectorAll("[data-a2ui-choice-group] [data-slot=toggle]")];
  assert.equal(chips.length, 3);
  assert.equal(chips[0].getAttribute("aria-pressed"), "true");
  chips[0].click();
  flushSync();
  await settle();
  assert.deepEqual(surface.dataModel.get("/selected"), []);

  chips[1].click();
  flushSync();
  await settle();
  assert.deepEqual(surface.dataModel.get("/selected"), ["beta"]);
  chips[2].click();
  flushSync();
  await settle();
  assert.deepEqual(surface.dataModel.get("/selected"), ["alphabet"]);
});

test("multiple checkbox choices filter and preserve string arrays", async (t) => {
  const { actions, surface } = await mountTicket05Surface(t, {
    components: [ChoicePicker],
    dataModel: { selected: [] },
    messages: [picker({ variant: "multipleSelection", filterable: true })],
  });

  const filter = document.querySelector("[data-a2ui-choice-filter]");
  assert.ok(filter);
  change(filter, "ALPH");
  await settle();
  let checkboxes = [...document.querySelectorAll("[data-a2ui-choice-group] [role=checkbox]")];
  assert.deepEqual(
    checkboxes.map((checkbox) => checkbox.textContent.trim()),
    ["Alpha", "Alphabet"]
  );

  checkboxes[0].click();
  flushSync();
  checkboxes[1].click();
  flushSync();
  await settle();
  assert.deepEqual(surface.dataModel.get("/selected"), ["alpha", "alphabet"]);

  change(filter, "");
  await settle();
  checkboxes = [...document.querySelectorAll("[data-a2ui-choice-group] [role=checkbox]")];
  assert.equal(checkboxes.length, 3);
  checkboxes[1].click();
  flushSync();
  await settle();
  assert.deepEqual(surface.dataModel.get("/selected"), ["alpha", "beta", "alphabet"]);

  checkboxes[0].click();
  flushSync();
  await settle();
  assert.deepEqual(surface.dataModel.get("/selected"), ["beta", "alphabet"]);
  assert.equal(actions.length, 0);
});

test("multiple chips select and remove independent values", async (t) => {
  const { surface } = await mountTicket05Surface(t, {
    components: [ChoicePicker],
    dataModel: { selected: ["alpha", "alphabet"] },
    messages: [picker({ variant: "multipleSelection", displayStyle: "chips" })],
  });

  const chips = [...document.querySelectorAll("[data-a2ui-choice-group] [data-slot=toggle]")];
  chips[1].click();
  flushSync();
  await settle();
  assert.deepEqual(surface.dataModel.get("/selected"), ["alpha", "beta", "alphabet"]);
  chips[0].click();
  flushSync();
  await settle();
  assert.deepEqual(surface.dataModel.get("/selected"), ["beta", "alphabet"]);
});

test("ChoicePicker literals do not receive a fake setter", async (t) => {
  await mountTicket05Surface(t, {
    components: [ChoicePicker],
    messages: [picker({ value: ["alpha"] })],
  });

  const radios = [...document.querySelectorAll("[role=radio]")];
  assert.equal(
    document.querySelector("[data-a2ui-choice-group]").getAttribute("aria-readonly"),
    "true"
  );
  radios[1].click();
  flushSync();
  await settle();
  assert.equal(radios[0].getAttribute("aria-checked"), "true");
  assert.equal(radios[1].getAttribute("aria-checked"), "false");
});
