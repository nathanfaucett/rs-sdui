import type { CatalogComponent, ComponentDefinition } from "@sdui/a2ui-svelte/authoring";
import ContainerView from "./ContainerView.svelte";
import { containerSchema, Container as SchemaContainer } from "./container-schema.ts";

export { containerSchema };

export const Container: ComponentDefinition<typeof containerSchema, typeof ContainerView> = {
  ...SchemaContainer,
  view: ContainerView,
} satisfies CatalogComponent;

export { default as ContainerView } from "./ContainerView.svelte";
