import assert from "node:assert/strict";
import { test } from "node:test";
import { basicCatalog as officialBasicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import { flushSync } from "svelte";
import { Row } from "../dist/components/row.js";
import { Text } from "../dist/components/text.js";
import { TextField } from "../dist/components/text-field.js";
import { document } from "./dom.js";
import {
  createTicket05Runtime,
  mountTicket05Surface,
  requiredFunction,
} from "./fixtures/ticket-05-runtime.js";
import { settle } from "./view-helpers.js";

function change(input, value, type = "input") {
  input.value = value;
  input.dispatchEvent(new Event(type, { bubbles: true }));
  flushSync();
}

test("TextField emits its official Basic schema and applies canonical defaults", () => {
  const { catalogDocument } = createTicket05Runtime([TextField]);
  const official = officialBasicCatalog.toJson();
  assert.deepEqual(catalogDocument.components.TextField, official.components.TextField);

  assert.deepEqual(TextField.schema.parse({ label: "Name", value: { "@path": "/name" } }), {
    label: "Name",
    value: { "@path": "/name" },
    variant: "shortText",
  });
  assert.deepEqual(
    TextField.schema.parse({
      label: "Bio",
      value: "",
      placeholder: "Tell us more",
      variant: "longText",
    }),
    { label: "Bio", value: "", placeholder: "Tell us more", variant: "longText" }
  );
  assert.throws(() => TextField.schema.parse({ label: "Name" }));
  assert.throws(() => TextField.schema.parse({ label: "Name", value: "", variant: "numeric" }));
});

test("TextField renders every UI SDK variant with controlled local writes", async (t) => {
  const { actions, processor, surface } = await mountTicket05Surface(t, {
    components: [Row, TextField, Text],
    functions: [requiredFunction],
    dataModel: { short: "", long: "Long body", number: "12.5", obscured: "secret" },
    messages: [
      {
        id: "root",
        component: "Row",
        children: ["short", "long", "number", "obscured", "mirror"],
      },
      {
        id: "short",
        component: "TextField",
        label: "Short",
        value: { "@path": "/short" },
        placeholder: "Short placeholder",
        "@accessibility": {
          label: "Short accessible",
          description: "Short description",
          live: "polite",
        },
        "@checks": [
          {
            condition: { "@call": "required", args: { value: { "@path": "/short" } } },
            message: "Short is required",
          },
        ],
      },
      {
        id: "long",
        component: "TextField",
        label: "Long",
        value: { "@path": "/long" },
        variant: "longText",
      },
      {
        id: "number",
        component: "TextField",
        label: "Number",
        value: { "@path": "/number" },
        variant: "number",
      },
      {
        id: "obscured",
        component: "TextField",
        label: "Password",
        value: { "@path": "/obscured" },
        variant: "obscured",
      },
      { id: "mirror", component: "Text", text: { "@path": "/short" } },
    ],
  });

  const fields = [...document.querySelectorAll("[data-a2ui-text-field]")];
  assert.equal(fields.length, 4);
  const short = fields[0].querySelector("[data-slot=input]");
  const long = fields[1].querySelector("[data-slot=textarea]");
  const number = fields[2].querySelector("[data-slot=number-input-control]");
  const obscured = fields[3].querySelector("[data-slot=password-input-control]");
  assert.ok(short && long && number && obscured);
  assert.equal(short.value, "");
  assert.equal(short.placeholder, "Short placeholder");
  assert.equal(long.value, "Long body");
  assert.equal(number.value, "12.5");
  assert.equal(obscured.value, "secret");
  assert.equal(obscured.type, "password");
  assert.equal(fields[0].getAttribute("aria-live"), "polite");
  assert.equal(short.getAttribute("aria-label"), "Short accessible");
  assert.equal(short.getAttribute("aria-description"), "Short description");

  const label = fields[0].querySelector("[data-slot=field-label]");
  const description = fields[0].querySelector("[data-slot=field-description]");
  const error = fields[0].querySelector("[data-slot=field-error]");
  assert.equal(label.textContent, "Short");
  assert.equal(label.htmlFor, short.id);
  assert.equal(description.textContent, "Short description");
  assert.equal(error.textContent, "Short is required");
  assert.equal(short.getAttribute("aria-invalid"), "true");
  assert.equal(short.getAttribute("aria-errormessage"), error.id);
  assert.ok(short.getAttribute("aria-describedby").includes(description.id));
  assert.ok(short.getAttribute("aria-describedby").includes(error.id));
  short.focus();
  assert.equal(document.activeElement, short);

  change(short, "Ada");
  await settle();
  assert.equal(surface.dataModel.get("/short"), "Ada");
  assert.equal(document.querySelector("[data-a2ui-text]").textContent.trim(), "Ada");
  assert.equal(short.getAttribute("aria-invalid"), null);
  assert.equal(fields[0].querySelector("[data-slot=field-error]"), null);
  assert.equal(actions.length, 0);

  processor.processMessages({
    version: "1.0",
    updateDataModel: { surfaceId: "main", path: "/short", value: "Grace" },
  });
  flushSync();
  await settle();
  assert.equal(short.value, "Grace");

  change(long, "");
  change(number, "13.25");
  change(obscured, "new secret");
  await settle();
  assert.equal(surface.dataModel.get("/long"), "");
  assert.equal(surface.dataModel.get("/number"), "13.25");
  assert.equal(surface.dataModel.get("/obscured"), "new secret");
  assert.equal(actions.length, 0);

  const toggle = fields[3].querySelector("[data-slot=password-input-toggle]");
  assert.equal(toggle.getAttribute("aria-label"), "Show password");
  toggle.click();
  flushSync();
  await settle();
  assert.equal(obscured.type, "text");
  assert.equal(toggle.getAttribute("aria-label"), "Hide password");
  toggle.click();
  flushSync();
  await settle();
  assert.equal(obscured.type, "password");
});

test("TextField literals stay controlled without a writable setter", async (t) => {
  await mountTicket05Surface(t, {
    components: [TextField],
    messages: [
      { id: "root", component: "TextField", label: "Literal", value: "Read only" },
    ],
  });

  const input = document.querySelector("[data-a2ui-text-field] [data-slot=input]");
  assert.ok(input);
  assert.equal(input.readOnly, true);
  change(input, "Changed");
  await settle();
  assert.equal(input.value, "Read only");
});
