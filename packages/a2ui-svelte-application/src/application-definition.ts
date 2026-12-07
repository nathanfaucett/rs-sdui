import { z } from "zod";
import {
  type CatalogDefinition,
  type CatalogFunction,
  defineCatalog,
} from "@sdui/a2ui-svelte/authoring";
import type { A2uiReturnType } from "@a2ui/web_core";
import { APPLICATION_CATALOG_ID } from "./application-id.ts";
import { ContainerCatalog } from "./components/catalog.ts";

const ThemeModeSchema = z.object({
  mode: z.enum(["light", "dark", "system"]).describe("The theme mode to set."),
});

const setThemeFunction: CatalogFunction = {
  name: "setTheme",
  schema: ThemeModeSchema,
  returnType: "boolean" as A2uiReturnType,
  description: "Sets the application theme (light, dark, or system).",
  execute: async () => false,
};

export const applicationDefinition: CatalogDefinition = defineCatalog({
  catalogId: APPLICATION_CATALOG_ID,
  title: "SDUI Application Components",
  description:
    "Components for building full application experiences with A2UI.",
  components: [ContainerCatalog],
  functions: [setThemeFunction],
});
