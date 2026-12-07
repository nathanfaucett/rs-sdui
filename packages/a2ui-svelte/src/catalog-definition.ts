import type {
  A2uiReturnType,
  DataContext,
  InferA2uiReturnType,
  Signal,
} from "@a2ui/web_core";
import type { z } from "zod";
import type { ResolveDynamicValue } from "./properties.js";

export interface CatalogComponent<Schema extends z.ZodType = z.ZodType> {
  readonly name: string;
  readonly schema: Schema;
  readonly view?: unknown;
  readonly allowedParents?: readonly string[];
  readonly allowedChildren?: readonly string[];
  readonly metadata?: Record<string, unknown>;
}

export type FunctionExecutor<
  Schema extends z.ZodType,
  Return extends A2uiReturnType,
> = (
  args: ResolveDynamicValue<z.output<Schema>>,
  context: DataContext,
  abortSignal?: AbortSignal,
) => InferA2uiReturnType<Return> | Signal<InferA2uiReturnType<Return>>;

export interface FunctionDefinition<
  Schema extends z.ZodType = z.ZodType,
  Return extends A2uiReturnType = A2uiReturnType,
> {
  readonly name: string;
  readonly schema: Schema;
  readonly returnType: Return;
  readonly description?: string;
  readonly allowedCallers?: "rendererOnly" | "agentOnly" | "rendererOrAgent";
  readonly requiresUserActivation?: boolean;
  readonly execute: FunctionExecutor<Schema, Return>;
}

export interface CatalogFunction {
  readonly name: string;
  readonly schema: z.ZodType;
  readonly returnType: string;
  readonly description?: string;
  readonly allowedCallers?: "rendererOnly" | "agentOnly" | "rendererOrAgent";
  readonly requiresUserActivation?: boolean;
  readonly execute: (
    args: never,
    context: DataContext,
    abortSignal?: AbortSignal,
  ) => unknown;
}

export interface CatalogDefinition {
  readonly catalogId: string;
  readonly schemaId?: string;
  readonly title?: string;
  readonly description?: string;
  readonly instructions?: string;
  readonly commonTypesUri?: string;
  readonly components: readonly CatalogComponent[];
  readonly functions?: readonly CatalogFunction[];
  readonly definitions?: readonly z.ZodType[];
}

export function defineFunction<
  const Schema extends z.ZodType,
  const Return extends A2uiReturnType,
>(
  definition: FunctionDefinition<Schema, Return>,
): FunctionDefinition<Schema, Return> {
  return definition;
}

export function defineCatalog<const Definition extends CatalogDefinition>(
  definition: Definition,
): Definition {
  return definition;
}
