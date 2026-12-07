<script lang="ts">
    import type { ResolveA2uiProps } from "@a2ui/web_core";
    import { Check } from "@lucide/svelte";
    import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
    import type { z } from "zod";
    import {
        commonAttributes,
        hasAttributeValue,
        type SharedViewProps,
    } from "../accessibility.js";
    import { weightClasses } from "../layout.js";
    import { cn } from "../utils.js";
    import type { checkBoxSchema } from "./check-box.js";

    import { Checkbox as CheckboxPrimitive } from "bits-ui";
    import CheckIcon from "@lucide/svelte/icons/check";
    import MinusIcon from "@lucide/svelte/icons/minus";

    type ValidationProps = Pick<
        ResolveA2uiProps<Record<string, never>>,
        "isValid" | "validationErrors" | "validationResults"
    >;
    type Props = ResolveViewProperties<z.output<typeof checkBoxSchema>> &
        SharedViewProps &
        ValidationProps;

    let {
        label,
        value,
        setValue,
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
    let labelledBy = $derived(
        hasAttributeValue(accessibility?.label)
            ? accessibilityLabelId
            : undefined,
    );

    function writeValue(next: boolean | "indeterminate") {
        if (typeof next === "boolean") setValue?.(next);
    }
</script>

<div
    data-a2ui-check-box
    class={["min-w-0", weight !== undefined && weightClasses]}
    style:--a2ui-weight={weight}
    {...commonAttributes(accessibility)}
>
    <div class="flex min-w-0 flex-col gap-2" data-invalid={isValid === false}>
        {#if hasAttributeValue(accessibility?.label)}
            <span id={accessibilityLabelId} class="sr-only">
                {accessibility?.label}
            </span>
        {/if}
        {#if hasAttributeValue(accessibility?.description)}
            <div id={descriptionId} class="text-sm text-muted-foreground">
                {accessibility?.description}
            </div>
        {/if}
        <div class="flex items-center gap-2">
            <CheckboxPrimitive.Root
                bind:checked={() => value, writeValue}
                disabled={!setValue}
                aria-label={accessibility?.label}
                aria-labelledby={labelledBy}
                aria-description={accessibility?.description}
                aria-invalid={isValid === false ? "true" : undefined}
                aria-errormessage={hasErrors ? errorId : undefined}
                data-slot="checkbox"
                class={cn(
                    "border-input dark:bg-input/30 data-checked:bg-primary data-checked:text-primary-foreground dark:data-checked:bg-primary data-checked:border-primary aria-invalid:aria-checked:border-primary aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 focus-visible:border-ring focus-visible:ring-ring/50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 flex size-4 items-center justify-center rounded-[4px] border transition-colors disabled:opacity-50 focus-visible:ring-3 aria-invalid:ring-3 peer relative shrink-0 outline-none after:absolute after:-inset-x-3 after:-inset-y-2 disabled:cursor-not-allowed",
                )}
            >
                {#snippet children({ checked, indeterminate })}
                    <div
                        data-slot="checkbox-indicator"
                        class="[&>svg]:size-3.5 grid place-content-center text-current transition-none"
                    >
                        {#if checked}
                            <CheckIcon />
                        {:else if indeterminate}
                            <MinusIcon />
                        {/if}
                    </div>
                {/snippet}
            </CheckboxPrimitive.Root>
            <label id={labelId} class="text-sm font-medium">{label}</label>
        </div>
        {#if hasErrors}
            <ul id={errorId} role="alert" class="text-sm text-destructive">
                {#each validationErrors as error}
                    <li>{error}</li>
                {/each}
            </ul>
        {/if}
    </div>
</div>
