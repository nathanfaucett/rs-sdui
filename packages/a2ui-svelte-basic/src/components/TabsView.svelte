<script lang="ts">
    import { A2uiNode } from "@sdui/a2ui-svelte";
    import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
    import type { z } from "zod";
    import {
        commonAttributes,
        type SharedViewProps,
    } from "../accessibility.js";
    import { viewNode } from "../component-node.js";
    import { weightClasses } from "../layout.js";
    import { cn } from "../utils.js";
    import type { tabsSchema } from "./tabs.js";

    import { Tabs as TabsPrimitive } from "bits-ui";
    import { TabsList, TabsTab, TabsPanel } from "@ui-sdk/svelte/tabs";

    type Props = ResolveViewProperties<z.output<typeof tabsSchema>> &
        SharedViewProps;
    let { tabs, weight, accessibility }: Props = $props();

    let selectedIndex = $state(0);
    let clampedIndex = $derived(
        Math.max(0, Math.min(selectedIndex, tabs.length - 1)),
    );
    let selectedValue = $derived(String(clampedIndex));

    $effect(() => {
        if (selectedIndex !== clampedIndex) selectedIndex = clampedIndex;
    });

    function changeSelection(value: string | null) {
        if (value !== null) selectedIndex = Number(value);
    }
</script>

<div
    data-a2ui-tabs
    data-slot="tabs"
    class={[
        "min-w-0 gap-2 group/tabs flex data-horizontal:flex-col",
        weight !== undefined && weightClasses,
    ]}
    style:--a2ui-weight={weight}
    {...commonAttributes(accessibility)}
>
    <TabsPrimitive.Root value={selectedValue} onValueChange={changeSelection}>
        <TabsList
            aria-label={accessibility?.label ?? "Tabs"}
            aria-description={accessibility?.description}
            class="inline-flex items-center justify-center gap-1 bg-muted p-1 rounded-lg"
        >
            {#each tabs as tab, index (tab.child.instanceId)}
                <TabsTab
                    value={String(index)}
                    class="px-3 py-1.5 text-sm font-medium transition-all focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50 data-[state=active]:bg-background data-[state=active]:text-foreground data-[state=active]:shadow-sm rounded-md"
                >
                    {tab.title}
                </TabsTab>
            {/each}
        </TabsList>
        {#each tabs as tab, index (tab.child.instanceId)}
            <TabsPanel
                value={String(index)}
                class="min-w-0 mt-2 ring-offset-background focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2"
            >
                <A2uiNode node={viewNode(tab.child)} />
            </TabsPanel>
        {/each}
    </TabsPrimitive.Root>
</div>
