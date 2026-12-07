import assert from "node:assert/strict";
import { test } from "node:test";
import { flushSync } from "svelte";
import TextView from "../dist/components/TextView.svelte";
import { document } from "./dom.js";
import ViewHarness from "./fixtures/ViewHarness.svelte";
import { mountView, settle } from "./view-helpers.js";

test("Text renders safe body Markdown and plain muted captions", async (t) => {
  const app = await mountView(t, ViewHarness, {
    view: TextView,
    props: {
      text: "**Bold** and *emphasis* with `code`.",
      weight: 0,
      accessibility: { label: "Formatted text", description: "Body copy", live: "polite" },
    },
  });
  const text = document.querySelector("[data-a2ui-text]");
  assert.ok(text);
  assert.equal(text.tagName, "DIV");
  assert.equal(text.querySelector("strong").textContent, "Bold");
  assert.equal(text.querySelector("em").textContent, "emphasis");
  assert.equal(text.querySelector("code").textContent, "code");
  assert.match(text.className, /text-inherit/);
  assert.equal(text.style.getPropertyValue("--a2ui-weight"), "0");
  assert.equal(text.getAttribute("role"), "note");
  assert.equal(text.getAttribute("aria-label"), "Formatted text");
  assert.equal(text.getAttribute("aria-description"), "Body copy");
  assert.equal(text.getAttribute("aria-live"), "polite");

  app.update({
    text: "**Caption stays literal**",
    variant: "caption",
    weight: 2,
    accessibility: { label: "Caption", hidden: true },
  });
  flushSync();
  const caption = document.querySelector("[data-a2ui-text]");
  assert.ok(caption);
  assert.equal(caption.tagName, "SPAN");
  assert.equal(caption.querySelector("strong"), null);
  assert.equal(caption.querySelector("em"), null);
  assert.equal(caption.textContent, "**Caption stays literal**");
  assert.match(caption.className, /text-sm/);
  assert.match(caption.className, /text-muted-foreground/);
  assert.equal(caption.style.getPropertyValue("--a2ui-weight"), "2");
  assert.equal(caption.hidden, true);
  assert.equal(caption.hasAttribute("inert"), true);
});

test("Text never renders agent HTML, links, images, or event attributes", async (t) => {
  await mountView(t, TextView, {
    text: [
      "<img src=x onerror=globalThis.textCompromised=true>",
      "<script>globalThis.textCompromised = true</script>",
      "[link](https://example.com)",
      "![image](https://example.com/image.png)",
      "**safe**",
    ].join("\n\n"),
  });
  const text = document.querySelector("[data-a2ui-text]");
  assert.ok(text);
  assert.equal(text.querySelector("script"), null);
  assert.equal(text.querySelector("img"), null);
  assert.equal(text.querySelector("a"), null);
  assert.equal(text.querySelector("[onerror]"), null);
  assert.equal(globalThis.textCompromised, undefined);
  assert.equal(text.querySelector("strong").textContent, "safe");
  assert.match(text.textContent, /link/);
});

test("Text keeps an exact plus visible without changing Markdown lists", async (t) => {
  const app = await mountView(t, ViewHarness, {
    view: TextView,
    props: { text: "+" },
  });
  const text = document.querySelector("[data-a2ui-text]");
  assert.ok(text);
  assert.equal(text.textContent, "+");
  assert.equal(text.querySelector("ul"), null);

  app.update({ text: "+ first\n+ second" });
  flushSync();
  await settle();
  assert.deepEqual(
    [...text.querySelectorAll("li")].map((item) => item.textContent),
    ["first", "second"]
  );
});
