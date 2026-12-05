<script lang="ts">
    import type { MessageProcessor } from "@a2ui/web_core";
    import { onDestroy } from "svelte";
    import A2uiSurface from "./A2uiSurface.svelte";
    import { SurfaceRegistry, setSurfaceRegistry } from "./surface-registry.js";
    import type { ViewComponent } from "./view.js";

    interface Props {
        processor: MessageProcessor<ViewComponent>;
        surfaceId: string;
    }

    let { processor, surfaceId }: Props = $props();
    // Reconnections create a fresh mount and processor.
    // svelte-ignore state_referenced_locally
    const registry = new SurfaceRegistry(processor);
    setSurfaceRegistry(registry);
    let surface = $derived(registry.get(surfaceId));

    onDestroy(() => registry.dispose());
</script>

<A2uiSurface {surface} />
