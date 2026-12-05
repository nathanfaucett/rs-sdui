<script lang="ts">
    import type { MessageProcessor } from "@a2ui/web_core";
    import type { FunctionCall } from "@a2ui/web_core/v1_0";
    import { onDestroy, untrack } from "svelte";
    import A2uiApplication from "./A2uiApplication.svelte";
    import type { RemoteApplicationRegistry } from "./remote-application.js";
    import { getSurfaceRegistry } from "./surface-registry.js";
    import type { ViewComponent } from "./view.js";

    interface Props {
        application?: string | undefined;
        backend: string;
        session?: string | undefined;
        online?: boolean | undefined;
        targetSurfaceId: string;
        statusCall?: FunctionCall | undefined;
        remoteApplications: RemoteApplicationRegistry;
    }

    let {
        application,
        backend,
        session = "default",
        online = true,
        targetSurfaceId,
        statusCall,
        remoteApplications,
    }: Props = $props();

    const registry = getSurfaceRegistry();
    if (!registry) {
        throw new Error(
            "Remote ApplicationHost requires an enclosing A2uiApplication",
        );
    }
    const parentRegistry = registry;
    let processor = $state.raw<MessageProcessor<ViewComponent>>();
    let ready = $state(false);
    let destroyed = false;

    onDestroy(() => {
        destroyed = true;
    });

    function reportStatus(status: string): void {
        const call = untrack(() => statusCall);
        const name = call?.["@call"];

        if (!call || !name || destroyed) return;
        void parentRegistry
            .callAgentFunction({
                "@call": name,
                catalogId: call.catalogId,
                args: { ...call.args, status },
            })
            .catch((error: unknown) => {
                if ((error as { code?: string }).code !== "CANCELLED") {
                    console.error("A2UI remote status call failed", error);
                }
            });
    }

    $effect(() => {
        const config = {
            application: application ?? "",
            backend,
            session,
            surfaceId: targetSurfaceId,
        };
        if (!online) {
            processor = undefined;
            ready = false;
            reportStatus("offline");
            return;
        }
        if (!config.application || !config.session) {
            processor = undefined;
            ready = false;
            reportStatus("error");
            return;
        }

        let active = true;
        let mounted;
        try {
            mounted = remoteApplications.connect(config);
        } catch (error) {
            console.error("A2UI remote connection failed", error);
            processor = undefined;
            ready = false;
            reportStatus("error");
            return;
        }

        processor = mounted.processor;
        ready = false;
        reportStatus("connected");
        const created = mounted.processor.onSurfaceCreated((surface) => {
            if (active && surface.id === config.surfaceId) ready = true;
        });
        const deleted = mounted.processor.onSurfaceDeleted((surfaceId) => {
            if (active && surfaceId === config.surfaceId) ready = false;
        });
        void mounted.done.then(
            () => {
                if (!active) return;
                processor = undefined;
                ready = false;
                reportStatus("offline");
            },
            (error: unknown) => {
                if (!active) return;
                console.error("A2UI remote connection failed", error);
                processor = undefined;
                ready = false;
                reportStatus("error");
            },
        );

        return () => {
            active = false;
            created.unsubscribe();
            deleted.unsubscribe();
            mounted.connection.close();
            mounted.processor.dispose();
            if (processor === mounted.processor) processor = undefined;
            ready = false;
        };
    });
</script>

{#if processor && ready}
    {#key processor}
        <A2uiApplication
            {processor}
            surfaceId={targetSurfaceId}
            {remoteApplications}
        />
    {/key}
{:else}
    <span role="status" data-application-host-placeholder={targetSurfaceId}>
        {online ? "Loading application…" : "Application offline"}
    </span>
{/if}
