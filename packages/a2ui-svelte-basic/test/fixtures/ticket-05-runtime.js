import { MessageProcessor } from "@a2ui/web_core";
import { A2uiSurface } from "@sdui/a2ui-svelte";
import { DynamicValue, defineCatalog, defineFunction } from "@sdui/a2ui-svelte/authoring";
import { emitCatalogJson } from "@sdui/a2ui-svelte/catalog-json";
import { createRuntimeCatalog } from "@sdui/a2ui-svelte/runtime-catalog";
import { flushSync, mount, unmount } from "svelte";
import { z } from "zod";
import { Weight } from "../../dist/schemas.js";
import { document, target } from "../dom.js";
import { settle } from "../view-helpers.js";

export const TICKET_05_CATALOG_ID = "https://example.com/catalogs/ticket-05.json";

export const requiredFunction = defineFunction({
  name: "required",
  schema: z.object({ value: DynamicValue }),
  returnType: "boolean",
  execute: ({ value }) => (Array.isArray(value) ? value.length > 0 : Boolean(value)),
});

export function createTicket05Runtime(components, functions = []) {
  const definition = defineCatalog({
    catalogId: TICKET_05_CATALOG_ID,
    title: "Ticket 05 component test catalog",
    components,
    functions,
    definitions: [Weight],
  });
  const catalogDocument = emitCatalogJson(definition);
  return {
    catalog: createRuntimeCatalog(catalogDocument, definition),
    catalogDocument,
    definition,
  };
}

export async function mountTicket05Surface(
  t,
  { components, functions = [], messages, dataModel, actions = [] }
) {
  const runtime = createTicket05Runtime(components, functions);
  const processor = new MessageProcessor([runtime.catalog], (action) => actions.push(action));
  processor.processMessages({
    version: "1.0",
    createSurface: {
      surfaceId: "main",
      catalogId: runtime.definition.catalogId,
      components: messages,
      dataModel,
    },
  });
  const surface = processor.getSurface("main");
  if (!surface) throw new Error("Ticket 05 test surface was not created");
  const app = mount(A2uiSurface, { target: target(), props: { surface } });
  let cleaned = false;
  async function cleanup() {
    if (cleaned) return;
    cleaned = true;
    await unmount(app);
    processor.dispose();
    document.body.replaceChildren();
  }
  t.after(cleanup);
  flushSync();
  await settle();
  return { ...runtime, actions, app, cleanup, processor, surface };
}
