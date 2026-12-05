<script lang="ts">
import A2uiSurface from "./A2uiSurface.svelte";
import { getSurfaceRegistry } from "./surface-registry.js";

interface Props {
  targetSurfaceId: string;
}

let { targetSurfaceId }: Props = $props();
const registry = getSurfaceRegistry();
if (!registry) {
  throw new Error("ApplicationHost requires an enclosing A2uiApplication");
}
let surface = $derived(registry.get(targetSurfaceId));
</script>

{#if surface}
  <A2uiSurface {surface} />
{:else}
  <span role="status" data-application-host-placeholder={targetSurfaceId}>Loading application…</span>
{/if}
