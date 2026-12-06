<script lang="ts">
    import type { MessageProcessor } from "@a2ui/web_core";
    import { A2uiSurface, type ViewComponent } from "@sdui/a2ui-svelte";
    import { onDestroy } from "svelte";
    import {
        type RemoteApplicationRegistry,
        setRemoteApplicationRegistry,
    } from "./remote-application.js";
    import { SurfaceRegistry, setSurfaceRegistry } from "./surface-registry.js";

    interface Props {
        processor: MessageProcessor<ViewComponent>;
        surfaceId: string;
        remoteApplications?: RemoteApplicationRegistry | undefined;
    }

    let { processor, surfaceId, remoteApplications }: Props = $props();
    // Reconnections create a fresh mount and processor.
    // svelte-ignore state_referenced_locally
    const registry = new SurfaceRegistry(processor, surfaceId);
    setSurfaceRegistry(registry);
    // svelte-ignore state_referenced_locally
    if (remoteApplications) setRemoteApplicationRegistry(remoteApplications);
    let surface = $derived(registry.get(surfaceId));

    onDestroy(() => registry.dispose());
</script>

<A2uiSurface {surface} />
