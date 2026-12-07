import { createRuntimeCatalog } from "@sdui/a2ui-svelte/runtime-catalog";
import type { DataContext } from "@a2ui/web_core";
import catalogDocument from "../catalog.json" with { type: "json" };
import { APPLICATION_CATALOG_ID } from "./application-id.js";
import ContainerView from "./components/ContainerView.svelte";
import { setTheme, type Theme } from "./theme.svelte.js";

export const applicationCatalog = createRuntimeCatalog(catalogDocument, {
  catalogId: APPLICATION_CATALOG_ID,
  components: [{ name: "Container", view: ContainerView }],
  functions: [
    {
      name: "setTheme",
      execute: (
        args: Record<string, unknown>,
        _context: DataContext,
        _abortSignal?: AbortSignal,
      ) => {
        const mode = args["mode"] as Theme | undefined;
        if (mode) {
          setTheme(mode);
          return true;
        }
        return false;
      },
    },
  ],
});

export { APPLICATION_CATALOG_ID };
export { theme, setTheme, getTheme, type Theme } from "./theme.svelte.js";
