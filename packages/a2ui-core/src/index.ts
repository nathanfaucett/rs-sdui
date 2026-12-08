export {
  createRuntimeCatalog,
  type RuntimeCatalogDefinition,
  type RuntimeComponentDefinition,
  type RuntimeFunctionDefinition,
} from "./runtime-catalog.js";

export { toViewProps } from "./runtime-properties.js";

export type { ViewComponent } from "./view-types.js";

export type {
  CatalogDefinition,
  CatalogComponent,
  CatalogFunction,
  FunctionDefinition,
  FunctionExecutor,
  ResolveDynamicValue,
  ResolveViewProperties,
  ResolveViewValue,
} from "./authoring.js";
