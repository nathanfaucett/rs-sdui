import type { ComponentNode } from "@a2ui/web_core";
import type { ViewComponent } from "@sdui/a2ui-svelte";

export function viewNode(node: ComponentNode): ComponentNode<ViewComponent> {
  // Runtime catalog construction attaches a Svelte view to every implementation.
  return node as ComponentNode<ViewComponent>;
}
