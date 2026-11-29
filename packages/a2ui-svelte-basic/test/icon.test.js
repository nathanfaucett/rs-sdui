import assert from "node:assert/strict";
import { test } from "node:test";
import { flushSync, mount, unmount } from "svelte";
import IconView from "../dist/components/IconView.svelte";
import { iconNames } from "../dist/components/icon.js";
import { document, target } from "./dom.js";
import ViewHarness from "./fixtures/ViewHarness.svelte";
import { mountView } from "./view-helpers.js";

test("every declared icon name has a static SVG implementation", async () => {
  assert.equal(iconNames.length, 59);
  for (const name of iconNames) {
    const host = target();
    const app = mount(IconView, { target: host, props: { name } });
    const svg = host.querySelector("svg");
    assert.ok(svg, name);
    assert.equal(svg.getAttribute("aria-hidden"), "true", name);
    assert.equal(host.querySelector("script"), null, name);
    await unmount(app);
    host.remove();
  }
});

test("off icon names render distinct Lucide SVG glyphs", async () => {
  async function svgContents(name) {
    const host = target();
    const app = mount(IconView, { target: host, props: { name } });
    const svg = host.querySelector("svg");
    assert.ok(svg, name);
    const contents = svg.innerHTML;
    await unmount(app);
    host.remove();
    return contents;
  }

  for (const [on, off] of [
    ["favorite", "favoriteOff"],
    ["star", "starOff"],
  ]) {
    assert.notEqual(
      await svgContents(on),
      await svgContents(off),
      `${on} and ${off} must differ`,
    );
  }
});

test("custom icon paths stay in a d attribute and never become markup", async (t) => {
  const maliciousPath =
    'M0 0h24"/><script>globalThis.iconCompromised = true</script><path d="';
  await mountView(t, IconView, {
    name: { svgPath: maliciousPath },
    accessibility: { description: "Custom shape" },
  });
  const path = document.querySelector("[data-a2ui-icon] path");
  assert.ok(path);
  assert.equal(path.getAttribute("d"), maliciousPath);
  assert.equal(document.querySelector("script"), null);
  assert.equal(globalThis.iconCompromised, undefined);
  assert.equal(document.querySelectorAll("[data-a2ui-icon] path").length, 1);
});

test("Icon updates glyphs with labels, weight, and hidden state", async (t) => {
  const app = await mountView(t, ViewHarness, {
    view: IconView,
    props: { name: "warning", weight: 2, accessibility: { label: "Warning" } },
  });
  const wrapper = document.querySelector("[data-a2ui-icon]");
  assert.ok(wrapper);
  let svg = wrapper.querySelector("svg");
  assert.equal(svg.getAttribute("role"), "img");
  assert.equal(svg.getAttribute("aria-label"), "Warning");
  assert.equal(svg.hasAttribute("aria-hidden"), false);
  assert.equal(wrapper.style.getPropertyValue("--a2ui-weight"), "2");

  app.update({
    name: { svgPath: "M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z" },
    accessibility: { label: "Home", hidden: true, live: "assertive" },
  });
  flushSync();
  svg = wrapper.querySelector("svg");
  assert.equal(svg.getAttribute("role"), "img");
  assert.equal(svg.getAttribute("aria-label"), "Home");
  assert.match(svg.querySelector("path").getAttribute("d"), /^M10 20/);
  assert.equal(wrapper.hidden, true);
  assert.equal(wrapper.hasAttribute("inert"), true);
  assert.equal(wrapper.getAttribute("aria-live"), "assertive");
});
