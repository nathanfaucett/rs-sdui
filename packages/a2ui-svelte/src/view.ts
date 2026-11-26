import type { ComponentApi } from "@a2ui/web_core";
import type { Component } from "svelte";

export type SvelteView<Props extends Record<string, unknown> = Record<string, unknown>> =
  Component<Props>;

export type ViewComponent = ComponentApi & {
  readonly view: SvelteView;
};
