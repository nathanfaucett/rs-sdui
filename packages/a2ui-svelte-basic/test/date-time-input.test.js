import assert from "node:assert/strict";
import { test } from "node:test";
import { basicCatalog as officialBasicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import { flushSync } from "svelte";
import { DateTimeInput } from "../dist/components/date-time-input.js";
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

function dateTime(overrides = {}) {
  return {
    id: "root",
    component: "DateTimeInput",
    label: "Appointment",
    value: { "@path": "/value" },
    ...overrides,
  };
}

test("DateTimeInput emits its official Basic schema with conditional ISO bounds", () => {
  const { catalogDocument } = createTicket05Runtime([DateTimeInput]);
  const official = officialBasicCatalog.toJson();
  assert.deepEqual(catalogDocument.components.DateTimeInput, official.components.DateTimeInput);

  assert.deepEqual(DateTimeInput.schema.parse({ value: "" }), {
    value: "",
    enableDate: false,
    enableTime: false,
  });
  assert.deepEqual(
    DateTimeInput.schema.parse({
      value: "2026-06-15T10:30",
      enableDate: true,
      enableTime: true,
      min: "2026-01-01T00:00",
      max: "2026-12-31T23:59",
      label: "Appointment",
    }),
    {
      value: "2026-06-15T10:30",
      enableDate: true,
      enableTime: true,
      min: "2026-01-01T00:00",
      max: "2026-12-31T23:59",
      label: "Appointment",
    }
  );
  assert.throws(() => DateTimeInput.schema.parse({ enableDate: true }));
  assert.throws(() => DateTimeInput.schema.parse({ value: "", min: 0 }));
});

test("date-only input converts ISO values and applies minimum and maximum bounds", async (t) => {
  const { processor, surface } = await mountTicket05Surface(t, {
    components: [DateTimeInput],
    dataModel: { value: "2026-01-01T23:30:00Z" },
    messages: [
      dateTime({
        enableDate: true,
        min: "2026-01-02",
        max: "2026-12-31",
        "@accessibility": { label: "Appointment date", description: "Date in 2026" },
      }),
    ],
  });

  const root = document.querySelector("[data-a2ui-date-input]");
  const day = root.querySelector("[data-type=day]");
  assert.equal(root.querySelector("[data-type=year]").value, "2026");
  assert.equal(root.querySelector("[data-type=month]").value, "01");
  assert.equal(day.value, "01");
  assert.equal(root.querySelector("[data-type=hour]"), null);
  assert.equal(day.getAttribute("aria-invalid"), "true");
  assert.equal(root.getAttribute("aria-label"), "Appointment date");
  const description = root.parentElement.querySelector("[data-slot=field-description]");
  assert.ok(root.getAttribute("aria-describedby").includes(description.id));

  day.focus();
  assert.equal(document.activeElement, day);
  key(day, "ArrowUp");
  await settle();
  assert.equal(surface.dataModel.get("/value"), "2026-01-02");
  assert.equal(day.getAttribute("aria-invalid"), null);

  processor.processMessages({
    version: "1.0",
    updateDataModel: { surfaceId: "main", path: "/value", value: "2027-01-01" },
  });
  flushSync();
  await settle();
  assert.equal(root.querySelector("[data-type=year]").value, "2027");
  assert.equal(day.getAttribute("aria-invalid"), "true");
});

test("time-only input validates and writes ISO times", async (t) => {
  const { actions, processor, surface } = await mountTicket05Surface(t, {
    components: [DateTimeInput],
    functions: [requiredFunction],
    dataModel: { value: "" },
    messages: [
      dateTime({
        enableTime: true,
        min: "09:00",
        max: "17:30",
        "@checks": [
          {
            condition: { "@call": "required", args: { value: { "@path": "/value" } } },
            message: "Time is required",
          },
        ],
      }),
    ],
  });

  const root = document.querySelector("[data-a2ui-time-input]");
  const error = document.querySelector("[data-slot=field-error]");
  assert.equal(root.querySelector("[data-type=year]"), null);
  assert.equal(root.querySelector("[data-type=hour]").value, "");
  assert.equal(root.querySelector("[data-type=minute]").value, "");
  assert.equal(root.getAttribute("aria-invalid"), "true");
  assert.equal(root.getAttribute("aria-errormessage"), error.id);
  assert.equal(error.textContent, "Time is required");

  processor.processMessages({
    version: "1.0",
    updateDataModel: { surfaceId: "main", path: "/value", value: "2026-06-15T10:30:45Z" },
  });
  flushSync();
  await settle();
  const hour = root.querySelector("[data-type=hour]");
  const minute = root.querySelector("[data-type=minute]");
  assert.equal(hour.value, "10");
  assert.equal(minute.value, "30");
  assert.equal(document.querySelector("[data-slot=field-error]"), null);

  key(minute, "ArrowUp");
  await settle();
  assert.equal(surface.dataModel.get("/value"), "10:31");
  assert.equal(actions.length, 0);
});

test("combined input writes ISO date-times", async (t) => {
  const { actions, surface } = await mountTicket05Surface(t, {
    components: [DateTimeInput],
    dataModel: { value: "2026-06-15T10:30:45Z" },
    messages: [
      dateTime({
        enableDate: true,
        enableTime: true,
        min: "2026-01-01T00:00",
        max: "2026-12-31T23:59",
      }),
    ],
  });

  const root = document.querySelector("[data-a2ui-date-input]");
  const day = root.querySelector("[data-type=day]");
  const minute = root.querySelector("[data-type=minute]");
  assert.equal(day.value, "15");
  assert.equal(root.querySelector("[data-type=hour]").value, "10");
  assert.equal(minute.value, "30");
  assert.equal(root.querySelector("[data-type=second]"), null);
  assert.equal(document.querySelector("[data-a2ui-time-input]"), null);

  key(minute, "ArrowUp");
  await settle();
  assert.equal(surface.dataModel.get("/value"), "2026-06-15T10:31");
  key(day, "ArrowUp");
  await settle();
  assert.equal(surface.dataModel.get("/value"), "2026-06-16T10:31");
  assert.equal(actions.length, 0);
});

test("DateTimeInput renders no control when both enable flags are false", async (t) => {
  await mountTicket05Surface(t, {
    components: [DateTimeInput],
    dataModel: { value: "" },
    messages: [dateTime()],
  });

  assert.equal(document.querySelector("[data-a2ui-date-input]"), null);
  assert.equal(document.querySelector("[data-a2ui-time-input]"), null);
});

test("DateTimeInput literals stay read-only without a setter", async (t) => {
  await mountTicket05Surface(t, {
    components: [DateTimeInput],
    messages: [dateTime({ value: "2026-06-15", enableDate: true })],
  });

  const day = document.querySelector("[data-a2ui-date-input] [data-type=day]");
  assert.equal(day.readOnly, true);
  key(day, "ArrowUp");
  await settle();
  assert.equal(day.value, "15");
});
