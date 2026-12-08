// Svelte-specialized helper
import type { z } from "zod";
import type { SvelteView } from "./view.js";
import type { ResolveViewProperties } from "@sdui/a2ui-core/properties";
import {
  defineComponent,
  type ComponentDefinition as CoreComponentDefinition,
} from "@sdui/a2ui-core/authoring";

export function defineSvelteComponent<
  const Schema extends z.ZodType,
  const View extends SvelteView<ResolveViewProperties<z.output<Schema>>>,
>(
  definition: Omit<CoreComponentDefinition<Schema, View>, "view"> & {
    view: View;
  },
): CoreComponentDefinition<Schema, View> {
  return defineComponent(definition);
}
