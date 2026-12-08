export { createRuntimeCatalog } from "@sdui/a2ui-core/runtime-catalog";
export type {
  RuntimeCatalogDefinition,
  RuntimeComponentDefinition,
  RuntimeFunctionDefinition,
} from "@sdui/a2ui-core/runtime-catalog";

import type { SvelteView } from "./view.js";
import type { Catalog } from "@a2ui/web_core";
import type { FunctionImplementation } from "@a2ui/web_core";
import type { ViewComponent } from "@sdui/a2ui-core";

// Type alias for consumers using Svelte views
export type RuntimeCatalog = Catalog<
  ViewComponent<SvelteView>,
  FunctionImplementation
>;
