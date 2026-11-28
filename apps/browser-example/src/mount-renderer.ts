import type { LitComponentApi } from "@a2ui/lit";
import type { Transport } from "@sdui/web";
import type { ViewComponent } from "@sdui/a2ui-svelte";
import type { MountedA2ui } from "./mount-types.js";

export type RendererName = "svelte" | "lit";
type AnyMount = MountedA2ui<ViewComponent> | MountedA2ui<LitComponentApi>;
export type RendererMount = (
  target: HTMLElement,
  surfaceId: string,
  transport: Transport
) => AnyMount;

/** Loads only the selected renderer module. Loading has no DOM or transport side effects. */
export async function loadRenderer(renderer: RendererName): Promise<RendererMount> {
  if (renderer === "svelte") {
    const { mountSvelteA2ui } = await import("./mount-a2ui-svelte.js");
    return mountSvelteA2ui;
  }

  const { mountA2ui } = await import("./mount-a2ui.js");
  return mountA2ui;
}
