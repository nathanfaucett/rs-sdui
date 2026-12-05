<script lang="ts">
    import type { FunctionCall } from "@a2ui/web_core/v1_0";
    import A2uiSurface from "./A2uiSurface.svelte";
    import RemoteApplicationHost from "./RemoteApplicationHost.svelte";
    import {
        getRemoteApplicationRegistry,
        hasRemoteApplicationRegistry,
    } from "./remote-application.js";
    import { getSurfaceRegistry } from "./surface-registry.js";

    interface Props {
        targetSurfaceId: string;
        application?: string | undefined;
        backend?: string | undefined;
        session?: string | undefined;
        online?: boolean | undefined;
        statusCall?: FunctionCall | undefined;
    }

    let {
        targetSurfaceId,
        application,
        backend,
        session,
        online = true,
        statusCall,
    }: Props = $props();

    const registry = getSurfaceRegistry();
    if (!registry) {
        throw new Error(
            "ApplicationHost requires an enclosing A2uiApplication",
        );
    }
    const remoteApplications = hasRemoteApplicationRegistry()
        ? getRemoteApplicationRegistry()
        : undefined;
    // svelte-ignore state_referenced_locally
    if (backend && !remoteApplications) {
        throw new Error(
            "Remote ApplicationHost requires a RemoteApplicationRegistry",
        );
    }
    let surface = $derived(registry.get(targetSurfaceId));
</script>

{#if backend}
    <RemoteApplicationHost
        {application}
        {backend}
        {session}
        {online}
        {targetSurfaceId}
        {statusCall}
        remoteApplications={remoteApplications!}
    />
{:else if surface}
    <A2uiSurface {surface} />
{:else}
    <span role="status" data-application-host-placeholder={targetSurfaceId}>
        Loading application…
    </span>
{/if}
