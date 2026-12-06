import { createRuntimeCatalog } from "@sdui/a2ui-svelte/runtime-catalog";
import catalogDocument from "../application.json" with { type: "json" };
import { APPLICATION_CATALOG_ID } from "./application-id.js";
import ContainerView from "./components/ContainerView.svelte";

export const applicationCatalog = createRuntimeCatalog(catalogDocument, {
  catalogId: APPLICATION_CATALOG_ID,
  components: [{ name: "Container", view: ContainerView }],
});

export { APPLICATION_CATALOG_ID };
