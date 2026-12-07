<script lang="ts">
    import { X } from "@lucide/svelte";
    import { A2uiNode } from "@sdui/a2ui-svelte";
    import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
    import type { z } from "zod";
    import {
        commonAttributes,
        hasAttributeValue,
        type SharedViewProps,
    } from "../accessibility.js";
    import { viewNode } from "../component-node.js";
    import { weightClasses } from "../layout.js";
    import { cn } from "../utils.js";
    import type { modalSchema } from "./modal.js";

    import { Dialog as DialogPrimitive } from "bits-ui";
    import XIcon from "@lucide/svelte/icons/x";
    import type { Snippet } from "svelte";
    import type { ComponentProps } from "svelte";

    type Props = ResolveViewProperties<z.output<typeof modalSchema>> &
        SharedViewProps;
    let { trigger, content, weight, accessibility }: Props = $props();

    let triggerElement: HTMLSpanElement | undefined;
    const focusableTrigger =
        'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'; // biome-ignore lint/suspicious/noExplicitAny: any

    function returnFocus() {
        return (
            triggerElement?.querySelector<HTMLElement>(focusableTrigger) ??
            triggerElement
        );
    }
</script>

<div
    data-a2ui-modal
    class={["min-w-0", weight !== undefined && weightClasses]}
    style:--a2ui-weight={weight}
    {...commonAttributes(accessibility)}
>
    <DialogPrimitive.Root>
        <DialogPrimitive.Trigger>
            {#snippet render({ props })}
                <span
                    {...props}
                    bind:this={triggerElement}
                    data-a2ui-modal-trigger
                    class="contents"
                    role={undefined}
                >
                    <!-- The catalog child owns its native role and tab stop; the SDK handles its bubbled click. -->
                    <A2uiNode node={viewNode(trigger)} />
                </span>
            {/snippet}
        </DialogPrimitive.Trigger>
        <DialogPrimitive.Portal>
            <div
                data-slot="dialog-overlay"
                class="bg-black/80 data-open:animate-in data-closed:animate-out data-closed:fade-out-0 data-open:fade-in-0 fixed inset-0 z-50"
            />
            <DialogPrimitive.Content
                data-slot="dialog-content"
                data-a2ui-modal-content
                initialFocus="content"
                finalFocus={returnFocus}
                class={cn(
                    "bg-popover text-popover-foreground data-open:animate-in data-closed:animate-out data-closed:fade-out-0 data-open:fade-in-0 data-closed:zoom-out-95 data-open:zoom-in-95 ring-foreground/10 grid max-w-[calc(100%_-_2rem)] gap-4 rounded-xl p-4 text-sm ring-1 duration-100 sm:max-w-sm fixed top-1/2 left-1/2 z-50 w-full -translate-x-1/2 -translate-y-1/2 outline-none",
                )}
                {...commonAttributes(accessibility)}
            >
                {#if hasAttributeValue(accessibility?.label)}
                    <div data-slot="dialog-title" class="sr-only">
                        {accessibility?.label}
                    </div>
                {/if}
                {#if hasAttributeValue(accessibility?.description)}
                    <div data-slot="dialog-description" class="sr-only">
                        {accessibility?.description}
                    </div>
                {/if}
                <DialogPrimitive.Close data-slot="dialog-close">
                    {#snippet child({ props })}
                        <button
                            variant="ghost"
                            class="absolute top-2 right-2 h-7 w-7 rounded-md"
                            size="icon-sm"
                            {...props}
                        >
                            <XIcon />
                            <span class="sr-only">Close</span>
                        </button>
                    {/snippet}
                </DialogPrimitive.Close>
                <div data-a2ui-modal-body class="min-w-0">
                    <A2uiNode node={viewNode(content)} />
                </div>
            </DialogPrimitive.Content>
        </DialogPrimitive.Portal>
    </DialogPrimitive.Root>
</div>
