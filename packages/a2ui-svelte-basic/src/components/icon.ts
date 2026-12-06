import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import IconView from "./IconView.svelte";
import { iconNames, iconSchema, Icon as SchemaIcon } from "./icon-schema.ts";

export { iconNames, iconSchema };

export const Icon: ComponentDefinition<typeof iconSchema, typeof IconView> = {
  ...SchemaIcon,
  view: IconView,
};
export { default as IconView } from "./IconView.svelte";
