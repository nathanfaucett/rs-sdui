import assert from "node:assert/strict";
import { test } from "node:test";
import { MessageProcessor } from "@a2ui/web_core";
import { A2uiSurface } from "@sdui/a2ui-svelte";
import axe from "axe-core";
import { flushSync, mount, unmount } from "svelte";
import { basicCatalog, CATALOG_ID } from "../dist/index.js";
import { document, target } from "./dom.js";
import { settle } from "./view-helpers.js";

test("all ticket 03 components pass automated accessibility checks in one surface", async (t) => {
  const processor = new MessageProcessor([basicCatalog]);
  processor.processMessages({
    version: "1.0",
    createSurface: {
      surfaceId: "main",
      catalogId: CATALOG_ID,
      components: [
        {
          id: "root",
          component: "Column",
          children: [
            "text",
            "caption",
            "image",
            "icon",
            "video",
            "audio",
            "row",
            "list",
            "card",
            "divider",
          ],
          "@accessibility": { label: "Component gallery" },
        },
        { id: "text", component: "Text", text: "**Body** copy" },
        { id: "caption", component: "Text", text: "Caption", variant: "caption" },
        { id: "image", component: "Image", url: "/image.png", description: "Example image" },
        {
          id: "icon",
          component: "Icon",
          name: "warning",
          "@accessibility": { label: "Warning" },
        },
        {
          id: "video",
          component: "Video",
          url: "/video.mp4",
          "@accessibility": { label: "Example video" },
        },
        { id: "audio", component: "AudioPlayer", url: "/audio.mp3", description: "Example audio" },
        {
          id: "row",
          component: "Row",
          children: ["rowText"],
          "@accessibility": { label: "Row group" },
        },
        { id: "rowText", component: "Text", text: "Row content" },
        {
          id: "list",
          component: "List",
          children: ["listText"],
          "@accessibility": { label: "List group" },
        },
        { id: "listText", component: "Text", text: "List content" },
        {
          id: "card",
          component: "Card",
          child: "cardText",
          "@accessibility": { label: "Card region" },
        },
        { id: "cardText", component: "Text", text: "Card content" },
        {
          id: "divider",
          component: "Divider",
          "@accessibility": { label: "Section boundary" },
        },
      ],
    },
  });
  const surface = processor.getSurface("main");
  assert.ok(surface);
  const app = mount(A2uiSurface, { target: target(), props: { surface } });
  flushSync();
  await settle();
  t.after(async () => {
    await unmount(app);
    processor.dispose();
    document.body.replaceChildren();
  });

  const results = await axe.run(document.body, {
    runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"] },
    rules: {
      // happy-dom has no rendered layout for contrast measurement.
      "color-contrast": { enabled: false },
      // A2UI Video has no caption-track property in this catalog version.
      "video-caption": { enabled: false },
    },
  });
  assert.deepEqual(
    results.violations.map((violation) => ({
      id: violation.id,
      nodes: violation.nodes.map((node) => ({ target: node.target, summary: node.failureSummary })),
    })),
    []
  );
});
