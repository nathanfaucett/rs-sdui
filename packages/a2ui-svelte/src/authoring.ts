import type { z } from "zod";
import type { ResolveViewProperties } from "./properties.js";
import type { SvelteView } from "./view.js";

type ViewForSchema<Schema extends z.ZodType> = SvelteView<
  ResolveViewProperties<z.output<Schema>>
>;

export interface ComponentDefinition<
  Schema extends z.ZodType = z.ZodType,
  View extends ViewForSchema<Schema> = ViewForSchema<Schema>,
> {
  readonly name: string;
  readonly schema: Schema;
  readonly view: View;
  readonly allowedParents?: readonly string[];
  readonly allowedChildren?: readonly string[];
  readonly metadata?: Record<string, unknown>;
}

export type WireProps<Definition extends { readonly schema: z.ZodType }> =
  z.input<Definition["schema"]>;

export type ViewProps<Definition extends { readonly schema: z.ZodType }> =
  ResolveViewProperties<z.output<Definition["schema"]>>;

export function defineComponent<
  const Schema extends z.ZodType,
  const View extends ViewForSchema<Schema>,
>(
  definition: ComponentDefinition<Schema, View>,
): ComponentDefinition<Schema, View> {
  return definition;
}

export function defineCatalogComponent<
  const Name extends string,
  const Schema extends z.ZodType,
>(
  name: Name,
  schema: Schema,
  options?: {
    allowedParents?: readonly string[];
    allowedChildren?: readonly string[];
    metadata?: Record<string, unknown>;
  },
): {
  name: Name;
  schema: Schema;
  view?: unknown;
  allowedParents?: readonly string[];
  allowedChildren?: readonly string[];
  metadata?: Record<string, unknown>;
} {
  return { name, schema, view: undefined, ...options };
}

export type { A2uiSchemaAnnotation, JsonSchemaObject } from "./annotations.js";
export {
  annotateSchema,
  externalReference,
  localDefinition,
} from "./annotations.js";
export {
  type CatalogComponent,
  type CatalogDefinition,
  type CatalogFunction,
  type FunctionDefinition,
  type FunctionExecutor,
} from "./catalog-definition.js";
export { defineCatalog, defineFunction } from "./catalog-definition.js";
export type {
  ResolveDynamicValue,
  ResolveViewProperties,
  ResolveViewValue,
} from "./properties.js";
export * from "./wire.js";
