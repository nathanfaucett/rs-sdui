import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { emitCatalogJson } from "@sdui/a2ui-svelte/catalog-json";
import {
  AudioPlayer,
  basicDefinition,
  Card,
  Column,
  Divider,
  Icon,
  Image,
  List,
  Row,
  Text,
  Video,
} from "../dist/authoring.js";
import { basicCatalog, basicComponents } from "../dist/index.js";

const official = JSON.parse(
  await readFile(
    new URL("../../../apps/browser-example/rust/catalog.json", import.meta.url),
    "utf8"
  )
);
const components = { Text, Image, Icon, Video, AudioPlayer, Row, Column, List, Card, Divider };

test("all ticket 03 schemas emit the exact official Basic definitions", () => {
  const document = emitCatalogJson(basicDefinition);
  assert.deepEqual(Object.keys(document.components), Object.keys(components));
  for (const [name, definition] of Object.entries(components)) {
    assert.equal(definition.name, name);
    assert.deepEqual(document.components[name], official.components[name], name);
  }
  assert.deepEqual(document.$defs.Weight, official.$defs.Weight);
  assert.deepEqual(
    document.$defs.anyComponent.oneOf,
    Object.keys(components).map((name) => ({ $ref: `#/components/${name}` }))
  );
});

test("schemas apply official defaults and reject invalid properties", () => {
  assert.deepEqual(Text.schema.parse({ text: "Hello" }), { text: "Hello", variant: "body" });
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
  assert.equal(AudioPlayer.schema.parse({ url: "/audio.mp3" }).url, "/audio.mp3");
  assert.equal(Video.schema.parse({ url: "/video.mp4" }).url, "/video.mp4");
  assert.equal(Card.schema.parse({ child: "content" }).child, "content");
  assert.equal(Icon.schema.parse({ name: "warning" }).name, "warning");
  assert.equal(Icon.schema.parse({ name: { svgPath: "M0 0" } }).name.svgPath, "M0 0");
  assert.throws(() => Text.schema.parse({ text: 1 }));
  assert.throws(() => Image.schema.parse({ url: "/image.png", fit: "scale-down" }));
  assert.throws(() => Icon.schema.parse({ name: "notAnIcon" }));
  assert.throws(() => Row.schema.parse({ children: [], justify: "space-between" }));
  assert.throws(() => Card.schema.parse({ child: ["one", "two"] }));
  assert.throws(() => Divider.schema.parse({ axis: "diagonal" }));
});

test("the view-extended runtime preserves every generated document property", () => {
  const document = emitCatalogJson(basicDefinition);
  assert.equal(basicComponents.length, 10);
  assert.deepEqual(
    basicComponents.map((component) => component.name),
    Object.keys(components)
  );
  assert.deepEqual(basicCatalog.toJson(), document);
});
