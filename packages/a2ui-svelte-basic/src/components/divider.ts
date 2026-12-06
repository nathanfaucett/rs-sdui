import type { ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import DividerView from "./DividerView.svelte";
import { dividerSchema, Divider as SchemaDivider } from "./divider-schema.ts";

export { dividerSchema };

export const Divider: ComponentDefinition<typeof dividerSchema, typeof DividerView> = {
  ...SchemaDivider,
  view: DividerView,
};
export { default as DividerView } from "./DividerView.svelte";
