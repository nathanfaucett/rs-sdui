<script lang="ts">
import type { SurfaceModel } from "@a2ui/web_core";
import A2uiResolvedSurface from "./A2uiResolvedSurface.svelte";
import type { ViewComponent } from "./view.js";

interface Props {
  surface?: SurfaceModel<ViewComponent> | undefined;
}

let { surface }: Props = $props();
</script>

{#if surface}
  {#key surface}
    <A2uiResolvedSurface {surface} />
  {/key}
{/if}
