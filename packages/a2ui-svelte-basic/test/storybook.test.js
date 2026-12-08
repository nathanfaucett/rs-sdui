import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import * as storyGenerator from "../scripts/generate-stories.ts";
import { iconNames } from "../src/components/icon.ts";
import { basicDefinition } from "../src/definitions.ts";

const { basicStoryFixtures, generateBasicStories } = storyGenerator;
const componentNames = basicDefinition.components.map(
  (component) => component.name,
);

test("generation rejects a missing component fixture", () => {
  assert.throws(
    () => generateBasicStories({}),
    /Missing Storybook fixture for Basic component Text/,
  );
});

test("generation covers every Basic component in catalog order", () => {
  assert.deepEqual(
    generateBasicStories().map((story) => story.componentName),
    componentNames,
  );
});

test("every enum value generates one single-property story, including union members", () => {
  const enums = {
    Text: { variant: ["caption", "body"] },
    Image: {
      fit: ["contain", "cover", "fill", "none", "scaleDown"],
      variant: [
        "icon",
        "avatar",
        "smallFeature",
        "mediumFeature",
        "largeFeature",
        "header",
      ],
    },
    Icon: { name: iconNames },
    Row: {
      justify: [
        "center",
        "end",
        "spaceAround",
        "spaceBetween",
        "spaceEvenly",
        "start",
        "stretch",
      ],
      align: ["start", "center", "end", "stretch"],
    },
    Column: {
      justify: [
        "start",
        "center",
        "end",
        "spaceBetween",
        "spaceAround",
        "spaceEvenly",
        "stretch",
      ],
      align: ["center", "end", "start", "stretch"],
    },
    List: {
      direction: ["vertical", "horizontal"],
      align: ["start", "center", "end", "stretch"],
    },
    Divider: { axis: ["horizontal", "vertical"] },
    Button: { variant: ["default", "primary", "borderless"] },
    TextField: { variant: ["longText", "number", "shortText", "obscured"] },
    ChoicePicker: {
      variant: ["multipleSelection", "mutuallyExclusive"],
      displayStyle: ["checkbox", "chips"],
    },
  };
  const stories = generateBasicStories();
  for (const [componentName, properties] of Object.entries(enums)) {
    const story = stories.find(
      (candidate) => candidate.componentName === componentName,
    );
    assert.ok(story, componentName);
    const expectedNames = Object.entries(properties).flatMap(
      ([property, values]) => values.map((value) => `${property}: ${value}`),
    );
    const actualNames = [
      ...story.source.matchAll(
        /export const \w+: Story = \{\n {2}name: "([^"]+)"/g,
      ),
    ]
      .map((match) => match[1])
      .filter((name) => name.includes(": "));
    assert.deepEqual(actualNames, expectedNames, componentName);
    for (const [property, values] of Object.entries(properties)) {
      for (const value of values) {
        assert.ok(
          story.source.includes(
            `args: { ...baseArgs, ${property}: ${JSON.stringify(value)}`,
          ),
          `${componentName}.${property}: ${value}`,
        );
      }
    }
  }
});

test("checkable components generate validation examples with isolated data models", () => {
  const expectedData = {
    Button: "enabled: false",
    TextField: 'name: ""',
    CheckBox: "notificationsEnabled: false",
    ChoicePicker: "selectedLanguages: []",
    Slider: "completion: 0",
    DateTimeInput: 'appointment: ""',
  };
  const stories = generateBasicStories();
  for (const [componentName, data] of Object.entries(expectedData)) {
    const story = stories.find(
      (candidate) => candidate.componentName === componentName,
    );
    assert.ok(story, componentName);
    assert.match(
      story.source,
      /export const Validation: Story = \{/,
      componentName,
    );
    assert.match(story.source, /name: "Validation"/, componentName);
    assert.ok(story.source.includes(data), `${componentName} validation data`);
    const validation = story.source.split(
      "export const Validation: Story = {",
    )[1];
    assert.match(validation, /parameters: \{ harness: \{/, componentName);
  }
  const directConditions = {
    Button: "/enabled",
    CheckBox: "/notificationsEnabled",
    Slider: "/completion",
  };
  for (const [componentName, path] of Object.entries(directConditions)) {
    const story = stories.find(
      (candidate) => candidate.componentName === componentName,
    );
    assert.ok(story, componentName);
    assert.match(
      story.source,
      new RegExp(`condition: \\{\\s*"@path": "${path}"\\s*\\}`),
      componentName,
    );
  }
});

test("Text stories apply schema defaults and expose schema-derived Controls", () => {
  const stories = generateBasicStories();
  const text = stories.find((story) => story.componentName === "Text");
  assert.ok(text);
  assert.equal(text.fileName, "Text.stories.ts");
  assert.match(text.source, /title: "Basic\/Text"/);
  assert.match(
    text.source,
    /text: "\*\*Generated\*\* from the Basic schema\."/,
  );
  assert.match(text.source, /variant: "body"/);
  assert.match(text.source, /export const Base: Story =/);
  assert.match(text.source, /export const VariantCaption: Story =/);
  assert.match(text.source, /export const VariantBody: Story =/);
  assert.equal(text.source.match(/export const \w+: Story =/g)?.length, 3);
  assert.match(text.source, /text: \{\s*control: "text",\s*description:/);
  assert.match(
    text.source,
    /variant: \{\s*control: "select",\s*options: \["caption", "body"\],\s*description: "A hint for the base text style\."/,
  );
});

test("Button stories include a semantic child and action without enum combinations", () => {
  const stories = generateBasicStories();
  assert.deepEqual(
    stories.map((story) => story.componentName),
    componentNames,
  );
  const button = stories.find((story) => story.componentName === "Button");
  assert.ok(button);
  assert.match(button.source, /title: "Basic\/Button"/);
  assert.match(button.source, /child: "buttonLabel"/);
  assert.match(button.source, /variant: "default"/);
  assert.match(button.source, /name: "save"/);
  assert.match(button.source, /source: "storybook"/);
  assert.match(
    button.source,
    /id: "buttonLabel",\s*component: "Text",\s*text: "Save changes"/,
  );
  assert.match(button.source, /action: \{\s*control: "object"/);
  assert.match(button.source, /child: \{\s*control: "text",\s*description:/);
  assert.match(button.source, /"@checks": \{\s*control: "object"/);
  assert.equal(button.source.match(/export const \w+: Story =/g)?.length, 5);
  for (const variant of ["Default", "Primary", "Borderless"]) {
    assert.match(
      button.source,
      new RegExp(`export const Variant${variant}: Story =`),
    );
  }
});

test("TextField stories bind their value to the data model", () => {
  const stories = generateBasicStories();
  assert.deepEqual(
    stories.map((story) => story.componentName),
    componentNames,
  );
  const textField = stories.find(
    (story) => story.componentName === "TextField",
  );
  assert.ok(textField);
  assert.match(textField.source, /title: "Basic\/TextField"/);
  assert.match(textField.source, /label: "Display name"/);
  assert.match(textField.source, /value: \{\s*"@path": "\/name"/);
  assert.match(textField.source, /variant: "shortText"/);
  assert.match(textField.source, /dataModel[^\n]*= \{\s*name: "Ada"/);
  assert.match(textField.source, /number: \{\s*dataModel: \{\s*name: "42"/);
  assert.match(textField.source, /\.\.\.harnessForArgs\(args, storyHarness\)/);

  assert.match(textField.source, /label: \{\s*control: "text",\s*description:/);
  assert.match(textField.source, /value: \{\s*control: "text",\s*description:/);
  assert.match(textField.source, /weight: \{\s*control: "number"/);
  assert.match(
    textField.source,
    /options: \["longText", "number", "shortText", "obscured"\]/,
  );
  assert.equal(textField.source.match(/export const \w+: Story =/g)?.length, 6);
  for (const variant of ["LongText", "Number", "ShortText", "Obscured"]) {
    assert.match(
      textField.source,
      new RegExp(`export const Variant${variant}: Story =`),
    );
  }
});

test("Weight Controls retain their catalog annotation", () => {
  const textField = generateBasicStories().find(
    (story) => story.componentName === "TextField",
  );
  assert.ok(textField);
  assert.match(
    textField.source,
    /weight: \{\s*control: "number",\s*description: "The relative weight of this component within a Row or Column\. This is similar to the CSS 'flex-grow' property\. Note: this may ONLY be set when the component is a direct descendant of a Row or Column\."/,
  );
});

test("semantic recipes provide children, nested content, and writable input models", () => {
  const stories = generateBasicStories();
  const expected = {
    Row: ["rowFirst", 'text: "Row First"'],
    Column: ["columnFirst", 'text: "Column First"'],
    List: [
      'componentId: "listItem"',
      'path: "/items"',
      '"@path": "label"',
      "items:",
    ],
    Card: ['child: "cardContent"', 'text: "Card Content"'],
    Tabs: [
      'title: "Overview"',
      'title: "Details"',
      "overviewPanel",
      "detailsPanel",
    ],
    Modal: [
      'trigger: "openModal"',
      'content: "modalContent"',
      'name: "open-details"',
    ],
    CheckBox: [
      '"@path": "/notificationsEnabled"',
      "notificationsEnabled: true",
    ],
    ChoicePicker: [
      '"@path": "/selectedLanguages"',
      'selectedLanguages: ["svelte"]',
    ],
    Slider: ['"@path": "/completion"', "completion: 40"],
    DateTimeInput: [
      '"@path": "/appointment"',
      'appointment: "2026-06-15T10:30"',
      "enableDate: true",
      "enableTime: true",
    ],
  };
  for (const [componentName, fragments] of Object.entries(expected)) {
    const story = stories.find(
      (candidate) => candidate.componentName === componentName,
    );
    assert.ok(story, componentName);
    for (const fragment of fragments)
      assert.ok(story.source.includes(fragment), componentName);
  }
});

test("layout fixtures establish dimensions with built-in layouts and A2UI recipes", () => {
  const stories = generateBasicStories();
  const row = stories.find((story) => story.componentName === "Row");
  const column = stories.find((story) => story.componentName === "Column");
  const divider = stories.find((story) => story.componentName === "Divider");
  const tabs = stories.find((story) => story.componentName === "Tabs");
  const modal = stories.find((story) => story.componentName === "Modal");
  assert.ok(row && column && divider && tabs && modal);
  for (const story of [row, column, divider, tabs, modal]) {
    assert.match(
      story.source,
      /parameters: \{ controls: \{ expanded: true \}, layout: "fullscreen" \}/,
    );
  }
  assert.match(column.source, /weight: 1/);
  assert.match(column.source, /componentId: "column"/);
  assert.match(
    column.source,
    /id: "root",\s*component: "Row",\s*children: \["column", "columnSpacer"\]/,
  );
  assert.match(
    column.source,
    /id: "columnSpacer",\s*component: "Image",[\s\S]*?variant: "header"/,
  );
  const verticalDivider = divider.source.split("vertical: {")[1];
  assert.match(verticalDivider, /componentId: "divider"/);
  assert.match(
    verticalDivider,
    /id: "root",\s*component: "Row",\s*children: \["dividerBefore", "divider", "dividerAfter"\]/,
  );
  assert.match(verticalDivider, /id: "dividerBefore",\s*component: "Text"/);
  assert.match(verticalDivider, /id: "dividerAfter",\s*component: "Text"/);
});

test("supporting components are rebuilt through their schemas with defaults", () => {
  const stories = generateBasicStories();
  const card = stories.find((story) => story.componentName === "Card");
  assert.ok(card);
  assert.match(
    card.source,
    /id: "cardContent",\s*component: "Text",\s*text: "Card Content",\s*variant: "body"/,
  );

  const buttonFixture = {
    properties: { child: "buttonLabel", action: { event: { name: "save" } } },
    supportingComponents: [
      { id: "buttonLabel", component: "Text", text: "Base label" },
    ],
    examples: [
      {
        name: "Explicit support",
        supportingComponents: [
          { id: "buttonLabel", component: "Text", text: "Example label" },
        ],
      },
    ],
  };
  const [button] = generateBasicStories({
    ...basicStoryFixtures,
    Button: buttonFixture,
  }).filter((story) => story.componentName === "Button");
  const example = button.source.split(
    "const explicitSupportSupportingComponents",
  )[1];
  assert.match(example, /text: "Example label",\s*variant: "body"/);

  assert.throws(
    () =>
      generateBasicStories({
        ...basicStoryFixtures,
        Button: {
          ...buttonFixture,
          supportingComponents: [
            { id: "buttonLabel", component: "Text", text: 1 },
          ],
        },
      }),
    (error) => {
      assert.match(error.message, /Button/);
      assert.match(error.message, /buttonLabel/);
      assert.match(error.message, /text/);
      return true;
    },
  );
});

test("all schema property categories expose Controls without internal harness args", () => {
  const stories = generateBasicStories();
  const choicePicker = stories.find(
    (story) => story.componentName === "ChoicePicker",
  );
  const slider = stories.find((story) => story.componentName === "Slider");
  const dateTime = stories.find(
    (story) => story.componentName === "DateTimeInput",
  );
  const checkBox = stories.find((story) => story.componentName === "CheckBox");
  const icon = stories.find((story) => story.componentName === "Icon");
  assert.ok(choicePicker && slider && dateTime && checkBox && icon);
  assert.match(
    choicePicker.source,
    /options: \{\s*control: "object",\s*description:/,
  );
  assert.match(
    choicePicker.source,
    /filterable: \{\s*control: "boolean",\s*description:/,
  );
  assert.match(slider.source, /min: \{\s*control: "number",\s*description:/);
  assert.match(slider.source, /value: \{\s*control: "number",\s*description:/);
  assert.match(
    checkBox.source,
    /value: \{\s*control: "boolean",\s*description:/,
  );
  assert.match(
    slider.source,
    /steps: \{\s*control: \{\s*type: "number",\s*min: 1\s*\}/,
  );
  assert.match(
    dateTime.source,
    /enableDate: \{\s*control: "boolean",\s*description:/,
  );
  assert.match(
    dateTime.source,
    /enableTime: \{\s*control: "boolean",\s*description:/,
  );
  assert.match(
    icon.source,
    /name: \{\s*control: "select",\s*options: \["accountCircle", "add", "arrowBack"/,
  );
  for (const story of stories) {
    const argTypes = story.source
      .split("argTypes:")[1]
      ?.split("parameters:")[0];
    assert.ok(argTypes, story.componentName);
    assert.doesNotMatch(
      argTypes,
      /supportingComponents|dataModel|onAction/,
      story.componentName,
    );
  }
});

test("media stories reference small valid local assets", async () => {
  const stories = generateBasicStories();
  const media = [
    ["Image", "gallery.svg", [0x3c, 0x73, 0x76, 0x67]],
    ["Video", "storybook.webm", [0x1a, 0x45, 0xdf, 0xa3]],
    ["AudioPlayer", "storybook.wav", [0x52, 0x49, 0x46, 0x46]],
  ];
  for (const [componentName, fileName, signature] of media) {
    const story = stories.find(
      (candidate) => candidate.componentName === componentName,
    );
    assert.ok(story, componentName);
    assert.ok(story.source.includes(`/media/${fileName}`), componentName);
    assert.doesNotMatch(story.source, /https?:\/\//, componentName);
    const bytes = await readFile(
      new URL(`../stories/assets/${fileName}`, import.meta.url),
    );
    assert.ok(bytes.length < 64 * 1024, `${fileName} must stay small`);
    assert.deepEqual(
      [...bytes.subarray(0, signature.length)],
      signature,
      fileName,
    );
  }
});

test("catalog order is a deterministic generated artifact used by preview", async () => {
  assert.equal(typeof storyGenerator.generateBasicStoryOrder, "function");
  const source = storyGenerator.generateBasicStoryOrder();
  assert.match(source, /Generated by generate:stories/);
  assert.ok(
    source.includes(
      `export const basicComponentOrder = ${JSON.stringify(componentNames)};`,
    ),
  );
  assert.equal(source, storyGenerator.generateBasicStoryOrder());
  assert.equal(
    await readFile(
      new URL("../stories/generated/catalog-order.ts", import.meta.url),
      "utf8",
    ),
    source,
  );
  const preview = await readFile(
    new URL("../.storybook/preview.ts", import.meta.url),
    "utf8",
  );
  assert.match(preview, /import "..\/stories\/generated\/catalog-order.js"/);
  assert.match(preview, /storySort:/);
  assert.match(preview, /__a2uiBasicComponentOrder/);
});

test("generation is deterministic and committed stories are current", async () => {
  const first = generateBasicStories();
  const second = generateBasicStories();
  assert.deepEqual(second, first);
  for (const story of first) {
    assert.equal(
      story.source.endsWith("\n\n"),
      false,
      `${story.fileName} ends with a blank line`,
    );
    const committed = await readFile(
      new URL(`../stories/generated/${story.fileName}`, import.meta.url),
      "utf8",
    );
    assert.equal(committed, story.source, story.fileName);
  }
});

test("invalid semantic fixtures identify the component and property", () => {
  const invalidFixtures = [
    {
      properties: { label: "Broken", value: "", variant: "numeric" },
    },
    {
      properties: { label: "Broken", value: "" },
      examples: [
        { name: "Broken example", properties: { variant: "numeric" } },
      ],
    },
  ];
  for (const fixture of invalidFixtures) {
    assert.throws(
      () => generateBasicStories({ ...basicStoryFixtures, TextField: fixture }),
      (error) => {
        assert.match(
          error.message,
          /Invalid Storybook fixture for TextField\.variant/,
        );
        assert.match(error.message, /numeric/);
        return true;
      },
    );
  }
});
