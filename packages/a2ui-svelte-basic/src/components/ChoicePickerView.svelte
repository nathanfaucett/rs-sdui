<script lang="ts">
    import type { ResolveA2uiProps } from "@a2ui/web_core";
    import { Check } from "@lucide/svelte";
    import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
    import { Checkbox, CheckboxGroup, CheckboxIndicator } from "@ui-sdk/svelte/checkbox";
    import {
        Field,
        FieldDescription,
        FieldError,
        FieldLabel,
    } from "@ui-sdk/svelte/field";
    import { Input } from "@ui-sdk/svelte/input";
    import { Radio, RadioGroup, RadioIndicator } from "@ui-sdk/svelte/radio";
    import { Toggle, ToggleGroup } from "@ui-sdk/svelte/toggle";
    import type { z } from "zod";
    import {
        commonAttributes,
        hasAttributeValue,
        type SharedViewProps,
    } from "../accessibility.js";
    import { weightClasses } from "../layout.js";
    import { cn } from "../utils.js";
    import type { choicePickerSchema } from "./choice-picker.js";

    type ValidationProps = Pick<
        ResolveA2uiProps<Record<string, never>>,
        "isValid" | "validationErrors" | "validationResults"
    >;
    type Props = ResolveViewProperties<z.output<typeof choicePickerSchema>> &
        SharedViewProps &
        ValidationProps;

    let {
        label,
        variant = "mutuallyExclusive",
        options,
        value,
        setValue,
        displayStyle = "checkbox",
        filterable = false,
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
    let filter = $state("");
    let hasLabel = $derived(hasAttributeValue(label));
    let hasAccessibilityLabel = $derived(hasAttributeValue(accessibility?.label));
    let hasDescription = $derived(hasAttributeValue(accessibility?.description));
    let hasErrors = $derived(isValid === false && validationErrors.length > 0);
    let groupLabelledBy = $derived(
        hasAccessibilityLabel ? accessibilityLabelId : hasLabel ? labelId : undefined
    );
    let toggleValue = $derived(variant === "multipleSelection" ? value : value.slice(0, 1));
    let groupDescribedBy = $derived.by(() => {
        const ids = [hasDescription ? descriptionId : undefined, hasErrors ? errorId : undefined].filter(
            (id) => id !== undefined
        );
        return ids.length > 0 ? ids.join(" ") : undefined;
    });
    let filteredOptions = $derived.by(() => {
        if (!filterable || filter === "") return options;
        const query = filter.toLowerCase();
        return options.filter((option) => option.label.toLowerCase().includes(query));
    });

    function writeExclusive(next: string | null) {
        setValue?.(next === null ? [] : [next]);
    }

    function writeSelection(next: string[]) {
        setValue?.(variant === "multipleSelection" ? [...next] : next.slice(0, 1));
    }

    let checkboxClasses = $derived(cn(
        "border-input dark:bg-input/30 data-checked:bg-primary data-checked:text-primary-foreground dark:data-checked:bg-primary data-checked:border-primary aria-invalid:aria-checked:border-primary aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 focus-visible:border-ring focus-visible:ring-ring/50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 flex size-4 items-center justify-center rounded-[4px] border transition-colors disabled:opacity-50 focus-visible:ring-3 aria-invalid:ring-3 peer relative shrink-0 outline-none after:absolute after:-inset-x-3 after:-inset-y-2 disabled:cursor-not-allowed",
    ));

    let radioClasses = $derived(cn(
        "border-input dark:bg-input/30 data-checked:bg-primary data-checked:border-primary aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 focus-visible:border-ring focus-visible:ring-ring/50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 flex size-4 items-center justify-center rounded-full border transition-colors disabled:opacity-50 focus-visible:ring-3 aria-invalid:ring-3 peer relative shrink-0 outline-none after:absolute after:-inset-x-3 after:-inset-y-2 disabled:cursor-not-allowed",
    ));

    let toggleClasses = $derived(cn(
        "border-input dark:bg-input/30 data-pressed:bg-primary data-pressed:text-primary-foreground dark:data-pressed:bg-primary data-pressed:border-primary aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 focus-visible:border-ring focus-visible:ring-ring/50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 inline-flex items-center justify-center gap-1.5 rounded-lg border bg-transparent px-2.5 py-1.5 text-sm font-medium transition-colors focus-visible:ring-3 aria-invalid:ring-3 disabled:pointer-events-none disabled:opacity-50 data-[orientation=vertical]:flex-col",
    ));

    let inputClasses = $derived(cn(
        "dark:bg-input/30 border-input focus-visible:border-ring focus-visible:ring-ring/50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 disabled:bg-input/50 dark:disabled:bg-input/80 h-8 rounded-lg border bg-transparent px-2.5 py-1 text-base transition-colors focus-visible:ring-3 aria-invalid:ring-3 md:text-sm w-full min-w-0 outline-none placeholder:text-muted-foreground disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50",
    ));
</script>

<div
    data-a2ui-choice-picker
    class={["min-w-0", weight !== undefined && weightClasses]}
    style:--a2ui-weight={weight}
    {...commonAttributes(accessibility)}
>
    {#if filterable}
        <Input
            bind:value={filter}
            data-a2ui-choice-filter
            placeholder="Filter options..."
            aria-label="Filter options"
            class={inputClasses}
        />
    {/if}
    <Field invalid={isValid === false} class="flex min-w-0 flex-col gap-2">
        {#if hasLabel}
            <FieldLabel id={labelId}>{label}</FieldLabel>
        {/if}
        {#if hasAccessibilityLabel}
            <span id={accessibilityLabelId} class="sr-only">{accessibility?.label}</span>
        {/if}
        {#if hasDescription}
            <FieldDescription id={descriptionId}>{accessibility?.description}</FieldDescription>
        {/if}
        {#if displayStyle === "chips"}
            <ToggleGroup
                bind:value={() => toggleValue, writeSelection}
                multiple={variant === "multipleSelection"}
                deselectable={true}
                disabled={!setValue}
                data-a2ui-choice-group
                aria-label={accessibility?.label}
                aria-labelledby={groupLabelledBy}
                aria-description={accessibility?.description}
                aria-describedby={groupDescribedBy}
                aria-invalid={isValid === false ? "true" : undefined}
                aria-errormessage={hasErrors ? errorId : undefined}
                class="flex flex-wrap gap-2"
            >
                {#each filteredOptions as option (option.value)}
                    <Toggle value={option.value} class={toggleClasses}>{option.label}</Toggle>
                {/each}
            </ToggleGroup>
        {:else if variant === "multipleSelection"}
            <CheckboxGroup
                bind:value={() => value, writeSelection}
                readOnly={!setValue}
                data-a2ui-choice-group
                aria-label={accessibility?.label}
                aria-labelledby={groupLabelledBy}
                aria-description={accessibility?.description}
                aria-invalid={isValid === false ? "true" : undefined}
                aria-errormessage={hasErrors ? errorId : undefined}
                class="flex flex-col gap-2"
            >
                {#each filteredOptions as option (option.value)}
                    <Checkbox value={option.value} class={checkboxClasses}>
                        <CheckboxIndicator><Check aria-hidden="true" /></CheckboxIndicator>
                        <span class="ml-2 text-sm">{option.label}</span>
                    </Checkbox>
                {/each}
            </CheckboxGroup>
        {:else}
            <RadioGroup
                bind:value={() => value[0] ?? null, writeExclusive}
                readOnly={!setValue}
                data-a2ui-choice-group
                aria-label={accessibility?.label}
                aria-labelledby={groupLabelledBy}
                aria-description={accessibility?.description}
                aria-invalid={isValid === false ? "true" : undefined}
                aria-errormessage={hasErrors ? errorId : undefined}
                class="flex flex-col gap-2"
            >
                {#each filteredOptions as option (option.value)}
                    <Radio value={option.value} class={radioClasses}>
                        <RadioIndicator />
                        <span class="ml-2 text-sm">{option.label}</span>
                    </Radio>
                {/each}
            </RadioGroup>
        {/if}
        {#if hasErrors}
            <FieldError id={errorId} role="alert" class="text-sm text-(--ui-destructive)"
                ><ul>
                    {#each validationErrors as error}
                        <li>{error}</li>
                    {/each}
                </ul></FieldError
            >
        {/if}
    </Field>
</div>
