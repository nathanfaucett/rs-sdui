<script lang="ts">
import { NodeResolver, type SurfaceModel } from "@a2ui/web_core";
import A2uiNode from "./A2uiNode.svelte";
import { SignalValue } from "./signal-value.js";
import type { ViewComponent } from "./view.js";

interface Props {
  surface?: SurfaceModel<ViewComponent> | undefined;
}

let { surface }: Props = $props();

let resolver = $derived.by(() => {
  if (typeof window === "undefined" || !surface) return undefined;
  return new NodeResolver(surface);
});
let root = $derived.by(() => (resolver ? new SignalValue(resolver.rootNode) : undefined));
let rootNode = $derived(root?.current);

$effect(() => {
  const owned = resolver;
  return () => owned?.dispose();
});
</script>

{#if rootNode}
  <A2uiNode node={rootNode} />
{/if}
