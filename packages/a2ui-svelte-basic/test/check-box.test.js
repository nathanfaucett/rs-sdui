import assert from "node:assert/strict";
import { test } from "node:test";
import { basicCatalog as officialBasicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import { flushSync } from "svelte";
import { CheckBox } from "../dist/components/check-box.js";
import { document } from "./dom.js";
import {
  createTicket05Runtime,
  mountTicket05Surface,
  requiredFunction,
} from "./fixtures/ticket-05-runtime.js";
import { settle } from "./view-helpers.js";

test("CheckBox emits its official Basic schema and preserves booleans", () => {
  const { catalogDocument } = createTicket05Runtime([CheckBox]);
  const official = officialBasicCatalog.toJson();
  assert.deepEqual(catalogDocument.components.CheckBox, official.components.CheckBox);

  assert.deepEqual(CheckBox.schema.parse({ label: "Enabled", value: false }), {
    label: "Enabled",
    value: false,
  });
  assert.deepEqual(CheckBox.schema.parse({ label: "Enabled", value: true }), {
    label: "Enabled",
    value: true,
  });
  assert.throws(() => CheckBox.schema.parse({ label: "Enabled", value: 0 }));
  assert.throws(() => CheckBox.schema.parse({ label: "Enabled", value: "false" }));
});

test("CheckBox reads and writes false without truthiness fallbacks", async (t) => {
  const { actions, processor, surface } = await mountTicket05Surface(t, {
    components: [CheckBox],
    functions: [requiredFunction],
    dataModel: { enabled: false },
    messages: [
      {
        id: "root",
        component: "CheckBox",
        label: "Enabled",
        value: { "@path": "/enabled" },
        weight: 0,
        "@accessibility": {
          label: "Feature enabled",
          description: "Controls the feature",
          live: "polite",
        },
        "@checks": [
          {
            condition: { "@call": "required", args: { value: { "@path": "/enabled" } } },
            message: "Enable the feature",
          },
        ],
      },
    ],
  });

  const wrapper = document.querySelector("[data-a2ui-check-box]");
  const checkbox = document.querySelector("[data-a2ui-check-box] [role=checkbox]");
  const label = document.querySelector("[data-a2ui-check-box] [data-slot=field-label]");
  const description = document.querySelector("[data-a2ui-check-box] [data-slot=field-description]");
  const error = document.querySelector("[data-a2ui-check-box] [data-slot=field-error]");
  assert.equal(wrapper.getAttribute("aria-live"), "polite");
  assert.equal(wrapper.style.getPropertyValue("--a2ui-weight"), "0");
  assert.equal(checkbox.getAttribute("aria-checked"), "false");
  assert.equal(checkbox.getAttribute("aria-label"), "Feature enabled");
  assert.equal(checkbox.getAttribute("aria-description"), "Controls the feature");
  assert.equal(checkbox.getAttribute("aria-invalid"), "true");
  assert.equal(label.textContent, "Enabled");
  const accessibilityLabel = wrapper.querySelector(".sr-only");
  assert.equal(accessibilityLabel.textContent, "Feature enabled");
  assert.equal(checkbox.getAttribute("aria-labelledby"), accessibilityLabel.id);
  assert.ok(checkbox.getAttribute("aria-describedby").includes(description.id));
  assert.equal(checkbox.getAttribute("aria-errormessage"), error.id);
  assert.equal(error.textContent, "Enable the feature");

  checkbox.focus();
  assert.equal(document.activeElement, checkbox);
  checkbox.click();
  flushSync();
  await settle();
  assert.equal(surface.dataModel.get("/enabled"), true);
  assert.equal(checkbox.getAttribute("aria-checked"), "true");
  assert.equal(document.querySelector("[data-slot=field-error]"), null);
  assert.equal(actions.length, 0);

  checkbox.click();
  flushSync();
  await settle();
  assert.equal(surface.dataModel.get("/enabled"), false);
  assert.equal(checkbox.getAttribute("aria-checked"), "false");

  processor.processMessages({
    version: "1.0",
    updateDataModel: { surfaceId: "main", path: "/enabled", value: true },
  });
  flushSync();
  await settle();
  assert.equal(checkbox.getAttribute("aria-checked"), "true");

  label.click();
  flushSync();
  await settle();
  assert.equal(surface.dataModel.get("/enabled"), false);
  assert.equal(actions.length, 0);
});

test("CheckBox literals remain read-only without a setter", async (t) => {
  await mountTicket05Surface(t, {
    components: [CheckBox],
    messages: [{ id: "root", component: "CheckBox", label: "Literal", value: false }],
  });

  const checkbox = document.querySelector("[data-a2ui-check-box] [role=checkbox]");
  assert.equal(checkbox.getAttribute("aria-checked"), "false");
  assert.equal(checkbox.getAttribute("aria-readonly"), "true");
  checkbox.click();
  flushSync();
  await settle();
  assert.equal(checkbox.getAttribute("aria-checked"), "false");
});
