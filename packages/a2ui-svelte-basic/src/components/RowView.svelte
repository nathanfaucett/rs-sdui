<script lang="ts">
    import { A2uiNode } from "@sdui/a2ui-svelte";
    import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
    import type { z } from "zod";
    import type { rowSchema } from "./row.js";
    import {
        commonAttributes,
        hasAttributeValue,
        type SharedViewProps,
    } from "../accessibility.js";
    import { viewNode } from "../component-node.js";
    import { alignClasses, justifyClasses, weightClasses } from "../layout.js";

    type Props = ResolveViewProperties<z.output<typeof rowSchema>> &
        SharedViewProps;
    let {
        children,
        justify = "start",
        align = "stretch",
        weight,
        accessibility,
    }: Props = $props();
    let classes = $derived([
        "flex w-full flex-row flex-wrap gap-4",
        justifyClasses[justify],
        alignClasses[align],
        weight !== undefined && weightClasses,
    ]);
</script>

<div
    data-a2ui-row
    class={classes}
    style:--a2ui-weight={weight}
    {...commonAttributes(accessibility)}
    role={hasAttributeValue(accessibility?.label) ? "group" : undefined}
    aria-label={accessibility?.label}
    aria-description={accessibility?.description}
>
    {#each children as child (child.id)}
        <A2uiNode node={viewNode(child)} />
    {/each}
</div>
