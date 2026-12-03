import { Catalog } from "@a2ui/web_core";
import type { ViewComponent } from "@sdui/a2ui-svelte";
import catalogDocument from "../../todo/catalog.json" with { type: "json" };

// This schema-only catalog declares agent commands and has no component views.
export const todoCatalog = Catalog.fromJson(catalogDocument) as Catalog<ViewComponent>;
export const TODO_CATALOG_ID = todoCatalog.id;
