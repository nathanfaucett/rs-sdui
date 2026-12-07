<script lang="ts">
    import { A2uiNode } from "@sdui/a2ui-svelte";
    import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
    import type { z } from "zod";
    import type { cardSchema } from "./card.js";
    import {
        commonAttributes,
        hasAttributeValue,
        type SharedViewProps,
    } from "../accessibility.js";
    import { viewNode } from "../component-node.js";
    import { weightClasses } from "../layout.js";
    import { cn } from "../utils.js";

    type Props = ResolveViewProperties<z.output<typeof cardSchema>> &
        SharedViewProps;
    let { child, weight, accessibility }: Props = $props();
    let classes = $derived(
        cn(
            "ring-foreground/10 bg-card text-card-foreground gap-(--card-spacing) overflow-hidden rounded-xl py-(--card-spacing) text-sm ring-1 [--card-spacing:--spacing(4)]",
            weight !== undefined && weightClasses,
        ),
    );
</script>

<div
    data-a2ui-card
    data-slot="card"
    class={classes}
    style:--a2ui-weight={weight}
    {...commonAttributes(accessibility)}
    role={hasAttributeValue(accessibility?.label) ? "region" : undefined}
    aria-label={accessibility?.label}
    aria-description={accessibility?.description}
>
    <A2uiNode node={viewNode(child)} />
</div>
