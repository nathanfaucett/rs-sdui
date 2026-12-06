<script lang="ts">
    import { A2uiNode } from "@sdui/a2ui-svelte";
    import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
    import type { z } from "zod";
    import type { containerSchema } from "./container.js";

    type Props = ResolveViewProperties<z.output<typeof containerSchema>> & {
        accessibility?: {
            hidden?: boolean;
            label?: string;
            description?: string;
        };
    };
    let {
        child,
        maxWidth = "lg",
        padding = true,
        weight,
        accessibility,
    }: Props = $props();

    const maxWidthClasses = {
        sm: "max-w-screen-sm",
        md: "max-w-screen-md",
        lg: "max-w-screen-lg",
        xl: "max-w-screen-xl",
        xxl: "max-w-screen-2xl",
        full: "max-w-full",
    } as const;
</script>

<div
    data-a2ui-container
    class={[
        "mx-auto w-full",
        maxWidthClasses[maxWidth],
        padding && "px-4 py-6 sm:px-6 lg:px-8",
        weight !== undefined && "min-w-0 shrink basis-0 grow-(--a2ui-weight)",
    ]}
    style:--a2ui-weight={weight}
    hidden={accessibility?.hidden}
    inert={accessibility?.hidden}
>
    <A2uiNode node={child as any} />
</div>
