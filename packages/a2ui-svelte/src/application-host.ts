import catalogDocument from "../application-host.json" with { type: "json" };
import ApplicationHostView from "./ApplicationHostView.svelte";
import { APPLICATION_HOST_CATALOG_ID } from "./application-host-id.js";
import { createRuntimeCatalog } from "./runtime-catalog.js";

export const applicationHostCatalog = createRuntimeCatalog(catalogDocument, {
  catalogId: APPLICATION_HOST_CATALOG_ID,
  components: [{ name: "ApplicationHost", view: ApplicationHostView }],
});

export { APPLICATION_HOST_CATALOG_ID };
