<script lang="ts">
    import type { ResolveA2uiProps } from "@a2ui/web_core";
    import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
    import type { z } from "zod";
    import {
        commonAttributes,
        hasAttributeValue,
        type SharedViewProps,
    } from "../accessibility.js";
    import { weightClasses } from "../layout.js";
    import { cn } from "../utils.js";
    import type { sliderSchema } from "./slider.js";

    import { Slider as SliderPrimitive } from "bits-ui";

    type ValidationProps = Pick<
        ResolveA2uiProps<Record<string, never>>,
        "isValid" | "validationErrors" | "validationResults"
    >;
    type Props = ResolveViewProperties<z.output<typeof sliderSchema>> &
        SharedViewProps &
        ValidationProps;

    let {
        label,
        min = 0,
        max,
        value,
        setValue,
        steps,
        weight,
        accessibility,
        isValid,
        validationErrors = [],
    }: Props = $props();

    const uid = $props.id();
    const labelId = `${uid}-label`;
    const accessibilityLabelId = `${uid}-accessibility-label`;
    const descriptionId = `${uid}-description`;
    const errorId = `${uid}-errors`;
    let hasErrors = $derived(isValid === false && validationErrors.length > 0);
    let hasAccessibilityLabel = $derived(
        hasAttributeValue(accessibility?.label),
    );
    let step = $derived(
        steps !== undefined && steps > 0 && max > min
            ? (max - min) / steps
            : undefined,
    );

    function writeValue(next: number | number[]) {
        if (typeof next === "number") setValue?.(next);
    }
</script>

<div
    data-a2ui-slider
    data-slot="slider"
    class={[
        "min-w-0 data-disabled:opacity-50 relative flex w-full touch-none items-center select-none",
        weight !== undefined && weightClasses,
    ]}
    style:--a2ui-weight={weight}
    {...commonAttributes(accessibility)}
>
    <div class="flex min-w-0 flex-col gap-2" data-invalid={isValid === false}>
        {#if hasAttributeValue(accessibility?.description)}
            <div id={descriptionId} class="text-sm text-muted-foreground">
                {accessibility?.description}
            </div>
        {/if}
        <SliderPrimitive.Root
            bind:value={() => value, writeValue}
            {min}
            {max}
            {...step === undefined ? {} : { step }}
            disabled={!setValue}
            data-orientation="horizontal"
        >
            {#snippet children({ thumbItems })}
                {#if hasAccessibilityLabel}
                    <span id={accessibilityLabelId} class="sr-only">
                        {accessibility?.label}
                    </span>
                {/if}
                <div class="flex items-center justify-between gap-2">
                    {#if hasAttributeValue(label)}
                        <label id={labelId} class="text-sm font-medium">
                            {label}
                        </label>
                    {/if}
                    <span
                        class="text-sm font-mono tabular-nums text-muted-foreground"
                    >
                        {value}
                    </span>
                </div>
                <span
                    data-slot="slider-track"
                    data-orientation="horizontal"
                    class="bg-muted rounded-full h-1 w-full relative grow overflow-hidden"
                >
                    <SliderPrimitive.Range
                        data-slot="slider-range"
                        class="bg-primary absolute h-full"
                    />
                </span>
                {#each thumbItems as thumb (thumb.index)}
                    <SliderPrimitive.Thumb
                        data-slot="slider-thumb"
                        index={thumb.index}
                        class="border-ring ring-ring/50 relative size-3 rounded-full border bg-white transition-[color,box-shadow] after:absolute after:-inset-2 hover:ring-3 focus-visible:ring-3 focus-visible:outline-hidden active:ring-3 block shrink-0 select-none disabled:pointer-events-none disabled:opacity-50"
                        aria-label={accessibility?.label}
                        aria-labelledby={hasAccessibilityLabel
                            ? accessibilityLabelId
                            : undefined}
                    />
                {/each}
            {/snippet}
        </SliderPrimitive.Root>
        {#if hasErrors}
            <ul id={errorId} role="alert" class="text-sm text-destructive">
                {#each validationErrors as error}
                    <li>{error}</li>
                {/each}
            </ul>
        {/if}
    </div>
</div>
