import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Catalog } from "@a2ui/web_core";
import { basicCatalog as officialBasicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import {
  AudioPlayer,
  Button,
  basicDefinition,
  Card,
  CheckBox,
  ChoicePicker,
  Column,
  DateTimeInput,
  Divider,
  Icon,
  Image,
  List,
  Modal,
  Row,
  Slider,
  Tabs,
  Text,
  TextField,
  Video,
} from "../dist/authoring.js";
import { basicCatalog, basicComponents, CATALOG_ID } from "../dist/index.js";
import {
  createBasicCatalogDocument,
  stringifyBasicCatalogJson,
} from "../scripts/basic-catalog-document.js";

const officialDocument = officialBasicCatalog.toJson();
const componentNames = [
  "Text",
  "Image",
  "Icon",
  "Video",
  "AudioPlayer",
  "Row",
  "Column",
  "List",
  "Card",
  "Tabs",
  "Modal",
  "Divider",
  "Button",
  "TextField",
  "CheckBox",
  "ChoicePicker",
  "Slider",
  "DateTimeInput",
];
const functionNames = [
  "required",
  "regex",
  "length",
  "numeric",
  "email",
  "formatString",
  "formatNumber",
  "formatCurrency",
  "formatDate",
  "pluralize",
  "openUrl",
  "and",
  "or",
  "not",
];
const sortedComponentNames = [...componentNames].sort();
const sortedFunctionNames = [...functionNames].sort();
const components = {
  Text,
  Image,
  Icon,
  Video,
  AudioPlayer,
  Row,
  Column,
  List,
  Card,
  Tabs,
  Modal,
  Divider,
  Button,
  TextField,
  CheckBox,
  ChoicePicker,
  Slider,
  DateTimeInput,
};

test("all 18 schemas and 14 functions emit the official document without order requirements", () => {
  const document = createBasicCatalogDocument();
  assert.deepEqual(
    basicDefinition.components.map((component) => component.name).sort(),
    sortedComponentNames,
  );
  assert.deepEqual(
    Object.keys(document.components).sort(),
    sortedComponentNames,
  );
  assert.deepEqual(Object.keys(document.functions).sort(), sortedFunctionNames);
  assert.deepEqual(document, officialDocument);
  for (const [name, definition] of Object.entries(components)) {
    assert.equal(definition.name, name);
    assert.deepEqual(
      document.components[name],
      officialDocument.components[name],
      name,
    );
  }
  assert.deepEqual(document.$defs.Weight, officialDocument.$defs.Weight);
});

test("generation is deterministic and the committed catalog is current", async () => {
  const first = stringifyBasicCatalogJson();
  const second = stringifyBasicCatalogJson();
  assert.equal(first, second);
  const committed = await readFile(
    new URL("../catalog.json", import.meta.url),
    "utf8",
  );
  assert.equal(committed, first);
  assert.deepEqual(JSON.parse(committed), officialDocument);
});

test("the view-extended runtime and loaded catalog preserve the document", () => {
  const document = createBasicCatalogDocument();
  assert.equal(basicCatalog.id, CATALOG_ID);
  assert.deepEqual(
    basicComponents.map((component) => component.name).sort(),
    sortedComponentNames,
  );
  assert.deepEqual(
    [...basicCatalog.components.keys()].sort(),
    sortedComponentNames,
  );
  assert.deepEqual(
    [...basicCatalog.functions.keys()].sort(),
    sortedFunctionNames,
  );
  assert.equal(basicCatalog.functions.has("@index"), false);
  assert.deepEqual(basicCatalog.toJson(), document);
  assert.deepEqual(Catalog.fromJson(document).toJson(), document);
  for (const name of functionNames) {
    assert.equal(
      typeof basicCatalog.functions.get(name).execute,
      "function",
      name,
    );
  }
});

test("schemas apply official defaults and reject invalid properties", () => {
  assert.deepEqual(Text.schema.parse({ text: "Hello" }), {
    text: "Hello",
    variant: "body",
  });
  assert.deepEqual(Image.schema.parse({ url: "/image.png" }), {
    url: "/image.png",
    fit: "fill",
    variant: "mediumFeature",
  });
  assert.deepEqual(Row.schema.parse({ children: [] }), {
    children: [],
    justify: "start",
    align: "stretch",
  });
  assert.deepEqual(Column.schema.parse({ children: [] }), {
    children: [],
    justify: "start",
    align: "stretch",
  });
  assert.deepEqual(List.schema.parse({ children: [] }), {
    children: [],
    direction: "vertical",
    align: "stretch",
  });
  assert.deepEqual(Divider.schema.parse({}), { axis: "horizontal" });
  assert.equal(
    AudioPlayer.schema.parse({ url: "/audio.mp3" }).url,
    "/audio.mp3",
  );
  assert.equal(Video.schema.parse({ url: "/video.mp4" }).url, "/video.mp4");
  assert.equal(Card.schema.parse({ child: "content" }).child, "content");
  assert.equal(Icon.schema.parse({ name: "warning" }).name, "warning");
  assert.equal(
    Icon.schema.parse({ name: { svgPath: "M0 0" } }).name.svgPath,
    "M0 0",
  );
  assert.throws(() => Text.schema.parse({ text: 1 }));
  assert.throws(() =>
    Image.schema.parse({ url: "/image.png", fit: "scale-down" }),
  );
  assert.throws(() => Icon.schema.parse({ name: "notAnIcon" }));
  assert.throws(() =>
    Row.schema.parse({ children: [], justify: "space-between" }),
  );
  assert.throws(() => Card.schema.parse({ child: ["one", "two"] }));
  assert.throws(() => Divider.schema.parse({ axis: "diagonal" }));
});
