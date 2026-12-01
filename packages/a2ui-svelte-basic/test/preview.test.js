import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import { test } from "node:test";
import { document } from "./dom.js";

registerHooks({
  resolve(specifier, context, nextResolve) {
    if (specifier.endsWith(".css")) {
      return { url: new URL(specifier, context.parentURL).href, shortCircuit: true };
    }
    if (specifier === "../stories/generated/catalog-order.js") {
      return {
        url: new URL("../stories/generated/catalog-order.ts", context.parentURL).href,
        shortCircuit: true,
      };
    }
    return nextResolve(specifier, context);
  },
  load(url, context, nextLoad) {
    if (url.endsWith(".css")) {
      return { format: "module", source: "export default {};", shortCircuit: true };
    }
    return nextLoad(url, context);
  },
});

const { default: preview } = await import("../.storybook/preview.ts");

test("preview toolbar applies dark and light themes to the document", (t) => {
  const root = document.documentElement;
  t.after(() => {
    root.classList.remove("dark");
    root.removeAttribute("style");
    document.body.removeAttribute("style");
  });

  assert.equal(preview.globalTypes.theme.defaultValue, "light");
  assert.deepEqual(preview.globalTypes.theme.toolbar.items, ["light", "dark"]);
  assert.equal(preview.decorators.length, 1);
  const decorate = preview.decorators[0];
  const story = () => "rendered story";

  assert.equal(decorate(story, { globals: { theme: "dark" } }), "rendered story");
  assert.equal(root.classList.contains("dark"), true);
  assert.equal(root.style.backgroundColor, "var(--background)");
  assert.equal(root.style.color, "var(--foreground)");
  assert.equal(document.body.style.backgroundColor, "var(--background)");
  assert.equal(document.body.style.color, "var(--foreground)");

  decorate(story, { globals: { theme: "light" } });
  assert.equal(root.classList.contains("dark"), false);
  assert.equal(root.style.backgroundColor, "var(--background)");
  assert.equal(root.style.color, "var(--foreground)");
});
