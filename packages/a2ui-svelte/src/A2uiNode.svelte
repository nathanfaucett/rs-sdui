<script lang="ts">
    import type { ComponentNode } from "@a2ui/web_core";
    import { createSubscriber } from "svelte/reactivity";
    import { toViewProps } from "@sdui/a2ui-core/runtime-properties";
    import { SignalValue } from "./signal-value.js";
    import type { ViewComponent } from "./view.js";

    interface Props {
        node: ComponentNode<ViewComponent>;
    }

    let { node }: Props = $props();

    let resolvedProps = $derived.by(() => new SignalValue(node.props));
    let viewProps = $derived.by(() => toViewProps(resolvedProps.current));
    let View = $derived(node.impl?.view);
    let disposedReader = $derived.by(() => {
        const subscribe = createSubscriber((update) => {
            const subscription = node.onDestroyed.subscribe(update);
            return () => subscription.unsubscribe();
        });
        return () => {
            subscribe();
            return node.disposed;
        };
    });
    let disposed = $derived(disposedReader());
</script>

{#if !disposed && node.state === "resolved" && View}
    {#key node.id}
        <View {...viewProps} />
    {/key}
{/if}
