<script lang="ts">
    import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
    import type { z } from "zod";
    import type { dividerSchema } from "./divider.js";
    import {
        commonAttributes,
        type SharedViewProps,
    } from "../accessibility.js";
    import { weightClasses } from "../layout.js";
    import { cn } from "../utils.js";

    import { Separator as SeparatorPrimitive } from "bits-ui";

    type Props = ResolveViewProperties<z.output<typeof dividerSchema>> &
        SharedViewProps;
    let { axis = "horizontal", weight, accessibility }: Props = $props();

    let wrapperClasses = $derived(
        cn(
            axis === "horizontal" ? "w-full" : "h-full self-stretch",
            weight !== undefined && weightClasses,
        ),
    );
    let separatorClasses = $derived(
        cn(
            "shrink-0 bg-border",
            axis === "horizontal" ? "h-px w-full" : "w-px self-stretch",
        ),
    );
</script>

<div
    data-a2ui-divider
    class={wrapperClasses}
    style:--a2ui-weight={weight}
    {...commonAttributes(accessibility)}
>
    <SeparatorPrimitive.Root
        orientation={axis}
        class={separatorClasses}
        aria-label={accessibility?.label}
        aria-description={accessibility?.description}
        data-slot="separator"
    />
</div>
