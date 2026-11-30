import type { Preview } from "@storybook/svelte-vite";
import "../src/styles.css";

const preview: Preview = {
  parameters: {
    options: {
      storySort: {
        order: [
          "Basic",
          [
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
          ],
        ],
      },
    },
  },
};

export default preview;
