import assert from "node:assert/strict";
import { test } from "node:test";
import { flushSync, mount, unmount } from "svelte";
import { document, target } from "./dom.js";
import ViewHarness from "./fixtures/ViewHarness.svelte";
import { settle } from "./view-helpers.js";

test("Text ignores stale asynchronous Markdown after a newer value arrives", async (t) => {
  const requests = [];
  const renderSimpleMarkdown = (value) =>
    new Promise((resolve) => {
      requests.push({ value, resolve });
    });
  t.mock.module(new URL("../dist/markdown.js", import.meta.url), {
    exports: { renderSimpleMarkdown },
  });
  const { default: TextView } = await import("../dist/components/TextView.svelte");
  const app = mount(ViewHarness, {
    target: target(),
    props: { view: TextView, props: { text: "**Old result**" } },
  });
  t.after(async () => {
    for (const request of requests) request.resolve("<p>cleanup</p>");
    await Promise.resolve();
    await unmount(app);
    document.body.replaceChildren();
  });
  flushSync();
  assert.deepEqual(
    requests.map((request) => request.value),
    ["**Old result**"]
  );

  app.update({ text: "*New result*" });
  flushSync();
  assert.deepEqual(
    requests.map((request) => request.value),
    ["**Old result**", "*New result*"]
  );

  requests[1].resolve("<p><em>New result</em></p>");
  await settle();
  let text = document.querySelector("[data-a2ui-text]");
  assert.equal(text.querySelector("em").textContent, "New result");
  assert.doesNotMatch(text.innerHTML, /Old result/);

  requests[0].resolve("<p><strong>Old result</strong></p>");
  await settle();
  text = document.querySelector("[data-a2ui-text]");
  assert.equal(text.querySelector("em").textContent, "New result");
  assert.equal(text.querySelector("strong"), null);
  assert.doesNotMatch(text.innerHTML, /Old result/);
});
