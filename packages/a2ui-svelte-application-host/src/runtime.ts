import { createRuntimeCatalog } from "@sdui/a2ui-core/runtime-catalog";
import type { RuntimeCatalog } from "@sdui/a2ui-svelte/runtime-catalog";
import catalogDocument from "../catalog.json" with { type: "json" };
import ApplicationHostView from "./ApplicationHostView.svelte";
import { APPLICATION_HOST_CATALOG_ID } from "./application-host-id.js";

export const applicationHostCatalog: RuntimeCatalog = createRuntimeCatalog(
  catalogDocument,
  {
    catalogId: APPLICATION_HOST_CATALOG_ID,
    components: [{ name: "ApplicationHost", view: ApplicationHostView }],
  },
);

export { APPLICATION_HOST_CATALOG_ID };
