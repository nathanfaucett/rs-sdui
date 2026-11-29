import type { Preview } from "@storybook/svelte-vite";
import "../src/styles.css";

const preview: Preview = {
  parameters: {
    options: {
      storySort: { order: ["Basic", ["Text", "Button", "TextField"]] },
    },
  },
};

export default preview;
