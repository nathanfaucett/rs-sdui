import type { DataContext, FunctionImplementation } from "@a2ui/web_core";
import { BASIC_FUNCTIONS } from "@a2ui/web_core/catalogs/basic/v1";
import type { RuntimeFunctionDefinition } from "@sdui/a2ui-svelte/runtime-catalog";
import {
  type BasicFunctionName,
  basicFunctionNames,
} from "./function-names.js";

const implementations = new Map(
  BASIC_FUNCTIONS.map((implementation) => [
    implementation.name,
    implementation,
  ]),
);

export function officialBasicFunction(
  name: BasicFunctionName,
): FunctionImplementation {
  const implementation = implementations.get(name);
  if (!implementation)
    throw new Error(`Official Basic function "${name}" is not available`);
  return implementation;
}

export const basicFunctions: readonly RuntimeFunctionDefinition[] =
  basicFunctionNames.map((name) => {
    const implementation = officialBasicFunction(name);
    return {
      name,
      execute: (args: never, context: DataContext, abortSignal?: AbortSignal) =>
        implementation.execute(args, context, abortSignal),
    };
  });
