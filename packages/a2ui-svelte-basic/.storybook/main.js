import "../stories/generated/catalog-order.js";

/** @type {import("@storybook/svelte-vite").StorybookConfig} */
const config = {
  stories: ["../stories/**/*.stories.ts"],
  staticDirs: [{ from: "../stories/assets", to: "/media" }],
  addons: [],
  framework: { name: "@storybook/svelte-vite", options: { docgen: false } },
  features: { interactions: false },
  viteFinal(config) {
    return {
      ...config,
      build: {
        ...config.build,
        rolldownOptions: {
          ...config.build?.rolldownOptions,
          output: {
            ...config.build?.rolldownOptions?.output,
            codeSplitting: {
              groups: [
                {
                  name: "ui-sdk",
                  test: /node_modules[\\/]@ui-sdk[\\/]/,
                },
                {
                  name: "a2ui-core",
                  test: /node_modules[\\/]@a2ui[\\/]web_core[\\/]/,
                },
                {
                  name: "storybook-addons",
                  test: /node_modules[\\/]@storybook[\\/]/,
                },
                {
                  name: "storybook-core",
                  test: /node_modules[\\/]storybook[\\/]/,
                },
              ],
            },
          },
        },
      },
    };
  },
};

export default config;
