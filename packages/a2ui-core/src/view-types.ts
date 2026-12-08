import type { ComponentApi } from "@a2ui/web_core";

export interface ViewComponent<ViewType = unknown> extends ComponentApi {
  readonly view: ViewType;
}
