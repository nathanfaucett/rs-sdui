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
    import type { textFieldSchema } from "./text-field.js";

    import { Input } from "@ui-sdk/svelte/input";
    import { Textarea } from "@ui-sdk/svelte/textarea";
    import { NumberInput } from "@ui-sdk/svelte/number-input";
    import { PasswordInput } from "@ui-sdk/svelte/password-input";
    import {
        Field,
        FieldLabel,
        FieldDescription,
        FieldError,
    } from "@ui-sdk/svelte/field";

    type ValidationProps = Pick<
        ResolveA2uiProps<Record<string, never>>,
        "isValid" | "validationErrors" | "validationResults"
    >;
    type Props = ResolveViewProperties<z.output<typeof textFieldSchema>> &
        SharedViewProps &
        ValidationProps;

    let {
        label,
        value,
        setValue,
        placeholder,
        variant = "shortText",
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
    let labelledBy = $derived(
        hasAccessibilityLabel ? accessibilityLabelId : undefined,
    );

    function writeValue(next: string) {
        setValue?.(next);
    }

    let numberValue = $derived.by(() => {
        if (value === "" || value === undefined) return null;
        const parsed = Number(value);
        return Number.isNaN(parsed) ? null : parsed;
    });

    function writeNumber(next: number | null) {
        setValue?.(next === null ? "" : String(next));
    }
</script>

<div
    data-a2ui-text-field
    class={["w-full min-w-0", weight !== undefined && weightClasses]}
    style:--a2ui-weight={weight}
    {...commonAttributes(accessibility)}
>
    <Field
        invalid={isValid === false}
        class="flex w-full min-w-0 flex-col gap-2"
    >
        {#if hasAttributeValue(label)}
            <FieldLabel id={labelId}>{label}</FieldLabel>
        {/if}
        {#if hasAccessibilityLabel}
            <span id={accessibilityLabelId} class="sr-only">
                {accessibility?.label}
            </span>
        {/if}
        {#if hasAttributeValue(accessibility?.description)}
            <FieldDescription id={descriptionId}>
                {accessibility?.description}
            </FieldDescription>
        {/if}
        {#if variant === "longText"}
            <Textarea
                bind:value={() => value, writeValue}
                disabled={!setValue}
                {placeholder}
                aria-label={accessibility?.label}
                aria-labelledby={labelledBy}
                aria-description={accessibility?.description}
                aria-invalid={isValid === false ? "true" : undefined}
                aria-errormessage={hasErrors ? errorId : undefined}
                data-slot="textarea"
            />
        {:else if variant === "obscured"}
            <PasswordInput
                bind:value={() => value, writeValue}
                disabled={!setValue}
                {placeholder}
                aria-label={accessibility?.label}
                aria-labelledby={labelledBy}
                aria-description={accessibility?.description}
                aria-invalid={isValid === false ? "true" : undefined}
                aria-errormessage={hasErrors ? errorId : undefined}
                data-slot="password-input"
            />
        {:else if variant === "number"}
            <NumberInput
                value={numberValue}
                onValueChange={writeNumber}
                disabled={!setValue}
                {placeholder}
                aria-label={accessibility?.label}
                aria-labelledby={labelledBy}
                aria-description={accessibility?.description}
                aria-invalid={isValid === false ? "true" : undefined}
                aria-errormessage={hasErrors ? errorId : undefined}
                data-slot="number-input"
            />
        {:else}
            <Input
                bind:value={() => value, writeValue}
                disabled={!setValue}
                {placeholder}
                aria-label={accessibility?.label}
                aria-labelledby={labelledBy}
                aria-description={accessibility?.description}
                aria-invalid={isValid === false ? "true" : undefined}
                aria-errormessage={hasErrors ? errorId : undefined}
                data-slot="input"
            />
        {/if}
        {#if hasErrors}
            <FieldError
                id={errorId}
                role="alert"
                class="text-sm text-(--ui-destructive)"
            >
                <ul>
                    {#each validationErrors as error}
                        <li>{error}</li>
                    {/each}
                </ul>
            </FieldError>
        {/if}
    </Field>
</div>
