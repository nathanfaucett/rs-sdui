import type { Preview } from "@storybook/svelte-vite";
import "../stories/generated/catalog-order.js";
import "../src/styles.css";

const preview: Preview = {
  globalTypes: {
    theme: {
      name: "Theme",
      description: "Global color theme",
      defaultValue: "light",
      toolbar: {
        icon: "circlehollow",
        items: ["light", "dark"],
      },
    },
  },
  decorators: [
    (Story, context) => {
      const root = document.documentElement;
      // biome-ignore lint/complexity/useLiteralKeys: Storybook globals use an index signature.
      root.classList.toggle("dark", context.globals["theme"] === "dark");
      for (const element of [root, document.body]) {
        element.style.backgroundColor = "var(--background)";
        element.style.color = "var(--foreground)";
      }
      return Story();
    },
  ],
  parameters: {
    options: {
      storySort: (a = { title: "" }, b = { title: "" }) => {
        if (a.title === b.title) return 0;
        const order = /** @type {string[]} */ Reflect.get(globalThis, "__a2uiBasicComponentOrder");
        return (
          order.indexOf(a.title.split("/")[1] ?? "") - order.indexOf(b.title.split("/")[1] ?? "")
        );
      },
    },
  },
};

export default preview;
