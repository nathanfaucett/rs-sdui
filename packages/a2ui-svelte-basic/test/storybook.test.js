import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { generateBasicStories } from "../scripts/generate-stories.ts";

test("Text stories apply schema defaults and expose schema-derived Controls", () => {
  const stories = generateBasicStories();
  const text = stories.find((story) => story.componentName === "Text");
  assert.ok(text);
  assert.equal(text.fileName, "Text.stories.ts");
  assert.match(text.source, /title: "Basic\/Text"/);
  assert.match(text.source, /text: "\*\*Generated\*\* from the Basic schema\."/);
  assert.match(text.source, /variant: "body"/);
  assert.match(text.source, /export const Base: Story =/);
  assert.match(text.source, /export const VariantCaption: Story =/);
  assert.match(text.source, /export const VariantBody: Story =/);
  assert.equal(text.source.match(/export const \w+: Story =/g)?.length, 3);
  assert.match(text.source, /text: \{\s*control: "object",\s*description:/);
  assert.match(
    text.source,
    /variant: \{\s*control: "select",\s*options: \["caption", "body"\],\s*description: "A hint for the base text style\."/
  );
});

test("Button stories include a semantic child and action without enum combinations", () => {
  const stories = generateBasicStories();
  assert.deepEqual(
    stories.map((story) => story.componentName),
    ["Text", "Button", "TextField"]
  );
  const button = stories.find((story) => story.componentName === "Button");
  assert.ok(button);
  assert.match(button.source, /title: "Basic\/Button"/);
  assert.match(button.source, /child: "buttonLabel"/);
  assert.match(button.source, /variant: "default"/);
  assert.match(button.source, /name: "save"/);
  assert.match(button.source, /source: "storybook"/);
  assert.match(button.source, /id: "buttonLabel",\s*component: "Text",\s*text: "Save changes"/);
  assert.match(button.source, /action: \{\s*control: "object"/);
  assert.match(button.source, /child: \{\s*control: "text",\s*description:/);
  assert.match(button.source, /"@checks": \{\s*control: "object"/);
  assert.equal(button.source.match(/export const \w+: Story =/g)?.length, 4);
  for (const variant of ["Default", "Primary", "Borderless"]) {
    assert.match(button.source, new RegExp(`export const Variant${variant}: Story =`));
  }
});

test("TextField stories bind their value to the data model", () => {
  const stories = generateBasicStories();
  assert.deepEqual(
    stories.map((story) => story.componentName),
    ["Text", "Button", "TextField"]
  );
  const textField = stories.find((story) => story.componentName === "TextField");
  assert.ok(textField);
  assert.match(textField.source, /title: "Basic\/TextField"/);
  assert.match(textField.source, /label: "Display name"/);
  assert.match(textField.source, /value: \{\s*"@path": "\/name"/);
  assert.match(textField.source, /variant: "shortText"/);
  assert.match(textField.source, /dataModel[^\n]*= \{\s*name: "Ada"/);

  assert.match(textField.source, /label: \{\s*control: "object",\s*description:/);
  assert.match(textField.source, /value: \{\s*control: "object",\s*description:/);
  assert.match(textField.source, /weight: \{\s*control: "number"/);
  assert.match(textField.source, /options: \["longText", "number", "shortText", "obscured"\]/);
  assert.equal(textField.source.match(/export const \w+: Story =/g)?.length, 5);
  for (const variant of ["LongText", "Number", "ShortText", "Obscured"]) {
    assert.match(textField.source, new RegExp(`export const Variant${variant}: Story =`));
  }
});

test("generation is deterministic and committed stories are current", async () => {
  const first = generateBasicStories();
  const second = generateBasicStories();
  assert.deepEqual(second, first);
  for (const story of first) {
    const committed = await readFile(
      new URL(`../stories/generated/${story.fileName}`, import.meta.url),
      "utf8"
    );
    assert.equal(committed, story.source, story.fileName);
  }
});

test("invalid semantic fixtures identify the component and property", () => {
  assert.throws(
    () =>
      generateBasicStories({
        TextField: {
          properties: { label: "Broken", value: "", variant: "numeric" },
        },
      }),
    (error) => {
      assert.match(error.message, /Invalid Storybook fixture for TextField\.variant/);
      assert.match(error.message, /numeric/);
      return true;
    }
  );
});
