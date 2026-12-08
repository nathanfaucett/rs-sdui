import {
  Catalog,
  createFunctionImplementation,
  type DataContext,
  type FunctionImplementation,
  JsonComponentApi,
  JsonFunctionApi,
} from "@a2ui/web_core";
import type { CatalogDefinition } from "./catalog-definition.js";
import type { ViewComponent } from "./view-types.js";

export interface RuntimeComponentDefinition<
  Name extends string = string,
  ViewType = unknown,
> {
  readonly name: Name;
  readonly view: ViewType;
}

export interface RuntimeFunctionDefinition<Name extends string = string> {
  readonly name: Name;
  readonly execute: (
    args: never,
    context: DataContext,
    abortSignal?: AbortSignal,
  ) => unknown;
}

export interface RuntimeCatalogDefinition<
  Definition extends CatalogDefinition = CatalogDefinition,
> {
  readonly catalogId: Definition["catalogId"];
  readonly components: readonly RuntimeComponentDefinition<
    Definition["components"][number]["name"],
    unknown
  >[];
  readonly functions?: readonly RuntimeFunctionDefinition<
    NonNullable<Definition["functions"]>[number]["name"]
  >[];
}

type Execute = (
  args: Record<string, unknown>,
  context: DataContext,
  abortSignal?: AbortSignal,
) => unknown;

function withView<ViewType>(
  source: JsonComponentApi,
  view: ViewType,
): ViewComponent<ViewType> {
  if (typeof view !== "function") {
    throw new TypeError(`Component "${source.name}" has an invalid view`);
  }
  class ViewLoadedComponent extends JsonComponentApi {
    get view(): ViewType {
      return view;
    }
  }
  return new ViewLoadedComponent(
    source.name,
    source.jsonSchema,
    () => source.schema,
  );
}

function withImplementation(
  source: JsonFunctionApi,
  definition: RuntimeFunctionDefinition,
): FunctionImplementation {
  const execute = definition.execute as unknown as Execute;
  const official = createFunctionImplementation(
    source,
    (args: Record<string, unknown>, context, abortSignal) =>
      execute(args, context, abortSignal),
  );
  class ExecutableLoadedFunction extends JsonFunctionApi {
    execute(
      args: Record<string, unknown>,
      context: DataContext,
      abortSignal?: AbortSignal,
    ): unknown {
      return official.execute(args, context, abortSignal);
    }
  }
  return new ExecutableLoadedFunction(
    source.name,
    source.jsonSchema,
    () => source.schema,
  );
}

export function createRuntimeCatalog<
  const Definition extends CatalogDefinition,
  ViewType,
>(
  document: Record<string, unknown>,
  definition: RuntimeCatalogDefinition<Definition>,
): Catalog<ViewComponent<ViewType>, FunctionImplementation> {
  const loaded = Catalog.fromJson(document);
  if (definition.catalogId !== loaded.id) {
    throw new Error(
      `Catalog ID "${definition.catalogId}" does not match "${loaded.id}"`,
    );
  }
  const views = new Map<string, ViewType>(
    definition.components.map((component) => [
      component.name,
      component.view as ViewType,
    ]),
  );
  const executors = new Map(
    definition.functions?.map((fn) => [fn.name, fn]) ?? [],
  );

  const components = [...loaded.components.values()].map((source) => {
    if (!(source instanceof JsonComponentApi)) {
      throw new TypeError(
        `Component "${source.name}" is not a loaded SDK component`,
      );
    }
    if (!views.has(source.name)) {
      throw new Error(`Component "${source.name}" is missing its view`);
    }
    return withView<ViewType>(source, views.get(source.name)!);
  });
  const functions = [...loaded.functions.values()].map((source) => {
    if (!(source instanceof JsonFunctionApi)) {
      throw new TypeError(
        `Function "${source.name}" is not a loaded SDK function`,
      );
    }
    const executor = executors.get(source.name);
    if (!executor)
      throw new Error(
        `Function "${source.name}" is missing its implementation`,
      );
    return withImplementation(source, executor);
  });

  if (components.length !== definition.components.length) {
    throw new Error(
      "The runtime definition contains components absent from the document",
    );
  }
  if (functions.length !== (definition.functions?.length ?? 0)) {
    throw new Error(
      "The runtime definition contains functions absent from the document",
    );
  }
  return loaded.copyWith({ components, functions });
}
