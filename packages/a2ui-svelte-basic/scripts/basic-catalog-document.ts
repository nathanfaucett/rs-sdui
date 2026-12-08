import { basicCatalog as officialBasicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import { emitCatalogJson } from "@sdui/a2ui-svelte/catalog-json";
import { basicDefinition } from "../src/definitions.ts";

const officialDocument = officialBasicCatalog.toJson();

export function createBasicCatalogDocument(): Record<string, unknown> {
  const generated = emitCatalogJson(basicDefinition);
  const generatedDefinitions = generated.$defs as Record<string, unknown>;
  const officialDefinitions = officialDocument.$defs as Record<string, unknown>;
  const localDefinitions = Object.fromEntries(
    Object.entries(generatedDefinitions).filter(
      ([name]) => name !== "anyComponent",
    ),
  );

  return {
    ...officialDocument,
    components: generated.components,
    functions: officialDocument.functions,
    $defs: {
      anyComponent: generatedDefinitions.anyComponent,
      anyFunction: officialDefinitions.anyFunction,
      ...localDefinitions,
    },
  };
}

export function stringifyBasicCatalogJson(): string {
  return `${JSON.stringify(createBasicCatalogDocument(), null, 2)}\n`;
}
