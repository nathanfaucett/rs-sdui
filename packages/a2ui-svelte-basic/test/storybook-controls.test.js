import assert from "node:assert/strict";
import { test } from "node:test";
import { DataModel } from "@a2ui/web_core";
import * as CheckBoxStories from "../stories/generated/CheckBox.stories.js";
import * as DateTimeInputStories from "../stories/generated/DateTimeInput.stories.js";
import * as SliderStories from "../stories/generated/Slider.stories.js";
import * as TextFieldStories from "../stories/generated/TextField.stories.js";
import { document } from "./dom.js";
import { mountView } from "./view-helpers.js";

const components = [
  {
    name: "TextField",
    stories: TextFieldStories,
    path: "/name",
    rootSelector: "[data-a2ui-text-field]",
    readValue(root) {
      return root.querySelector("[data-slot=input]").value;
    },
    Base: {
      initial: "Ada",
      edited: "Grace",
      initialValid: true,
      editedValid: true,
    },
    Validation: {
      initial: "",
      edited: "Grace",
      initialValid: false,
      editedValid: true,
    },
  },
  {
    name: "CheckBox",
    stories: CheckBoxStories,
    path: "/notificationsEnabled",
    rootSelector: "[data-a2ui-check-box]",
    readValue(root) {
      return (
        root.querySelector("[role=checkbox]").getAttribute("aria-checked") ===
        "true"
      );
    },
    Base: {
      initial: true,
      edited: false,
      initialValid: true,
      editedValid: false,
    },
    Validation: {
      initial: false,
      edited: true,
      initialValid: false,
      editedValid: true,
    },
  },
  {
    name: "Slider",
    stories: SliderStories,
    path: "/completion",
    rootSelector: "[data-a2ui-slider]",
    readValue(root) {
      return Number(root.querySelector("[data-slot=slider-thumb-input]").value);
    },
    Base: { initial: 40, edited: 70, initialValid: true, editedValid: true },
    Validation: {
      initial: 0,
      edited: 50,
      initialValid: false,
      editedValid: true,
    },
  },
  {
    name: "DateTimeInput",
    stories: DateTimeInputStories,
    path: "/appointment",
    rootSelector: "[data-a2ui-date-time-input]",
    readValue(root) {
      const input = root.querySelector("[data-a2ui-date-input]");
      assert.ok(input);
      const parts = Object.fromEntries(
        ["year", "month", "day", "hour", "minute"].map((part) => [
          part,
          input.querySelector(`[data-type=${part}]`).value,
        ]),
      );
      if (Object.values(parts).every((part) => part === "")) return "";
      return `${parts.year}-${parts.month}-${parts.day}T${parts.hour}:${parts.minute}`;
    },
    Base: {
      initial: "2026-06-15T10:30",
      edited: "2026-06-16T11:45",
      initialValid: true,
      editedValid: true,
    },
    Validation: {
      initial: "",
      edited: "2026-06-16T11:45",
      initialValid: false,
      editedValid: true,
    },
  },
];

function renderStory(stories, storyName, value) {
  const story = stories[storyName];
  const args = { ...story.args, ...(value === undefined ? {} : { value }) };
  const rendered = stories.default.render(args, {
    parameters: { ...stories.default.parameters, ...story.parameters },
  });
  return { args, rendered };
}

function readData(dataModel, path) {
  const model = new DataModel(dataModel);
  const value = model.get(path);
  model.dispose();
  return value;
}

test("TextField numeric variant controls retain their recipe value", async (t) => {
  const { args, rendered } = renderStory(TextFieldStories, "VariantNumber");
  assert.equal(args.value, "42");
  assert.deepEqual(rendered.props.properties.value, { "@path": "/name" });
  assert.equal(readData(rendered.props.dataModel, "/name"), "42");

  await mountView(t, rendered.Component, rendered.props);
  const input = document.querySelector(
    "[data-a2ui-text-field] [data-slot=number-input-control]",
  );
  assert.ok(input);
  assert.equal(input.value, "42");
});

for (const component of components) {
  for (const storyName of ["Base", "Validation"]) {
    test(`${component.name} ${storyName} generated controls preserve data bindings`, async (t) => {
      const recipe = component[storyName];
      for (const [phase, value, expected, valid] of [
        ["initial", undefined, recipe.initial, recipe.initialValid],
        ["edited", recipe.edited, recipe.edited, recipe.editedValid],
      ]) {
        await t.test(phase, async (t) => {
          const { args, rendered } = renderStory(
            component.stories,
            storyName,
            value,
          );
          assert.equal(
            args.value,
            expected,
            "control args contain the resolved primitive",
          );
          assert.deepEqual(rendered.props.properties.value, {
            "@path": component.path,
          });
          assert.equal(
            readData(rendered.props.dataModel, component.path),
            expected,
          );

          await mountView(t, rendered.Component, rendered.props);
          const root = document.querySelector(component.rootSelector);
          assert.ok(root);
          assert.equal(component.readValue(root), expected);
          assert.equal(
            root.querySelector("[data-slot=field-error]") === null,
            valid,
            "validation follows the referenced data-model value",
          );
        });
      }
    });
  }
}
