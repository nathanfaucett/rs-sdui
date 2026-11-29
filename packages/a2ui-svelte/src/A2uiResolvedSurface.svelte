<script lang="ts">
import { NodeResolver, type SurfaceModel } from "@a2ui/web_core";
import { onDestroy } from "svelte";
import A2uiNode from "./A2uiNode.svelte";
import { SignalValue } from "./signal-value.js";
import type { ViewComponent } from "./view.js";

interface Props {
  surface: SurfaceModel<ViewComponent>;
}

const { surface }: Props = $props();

// svelte-ignore state_referenced_locally
const resolver = new NodeResolver(surface);
const root = new SignalValue(resolver.rootNode);
let rootNode = $derived(root.current);

onDestroy(() => resolver.dispose());
</script>

{#if rootNode}
  <A2uiNode node={rootNode} />
{/if}
