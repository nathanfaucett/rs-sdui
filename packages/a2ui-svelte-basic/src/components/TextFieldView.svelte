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
import type { textFieldSchema } from "./text-field.js";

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
let visible = $state(false);
let hasErrors = $derived(isValid === false && validationErrors.length > 0);
let labelledBy = $derived(
  hasAttributeValue(accessibility?.label) ? accessibilityLabelId : undefined
);
let numberValue = $derived.by(() => {
  if (value === "") return null;
  const parsed = Number(value);
  return Number.isNaN(parsed) ? null : parsed;
});

function writeValue(next: string) {
  setValue?.(next);
}

function writeNumber(next: number | null) {
  setValue?.(next === null ? "" : String(next));
}

let inputClasses = $derived(cn(
  "dark:bg-input/30 border-input focus-visible:border-ring focus-visible:ring-ring/50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 disabled:bg-input/50 dark:disabled:bg-input/80 h-8 rounded-lg border bg-transparent px-2.5 py-1 text-base transition-colors focus-visible:ring-3 aria-invalid:ring-3 md:text-sm w-full min-w-0 outline-none placeholder:text-muted-foreground disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50",
));

let textareaClasses = $derived(cn(
  "border-input dark:bg-input/30 focus-visible:border-ring focus-visible:ring-ring/50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 disabled:bg-input/50 dark:disabled:bg-input/80 rounded-lg border bg-transparent px-2.5 py-2 text-base transition-colors focus-visible:ring-3 aria-invalid:ring-3 md:text-sm flex field-sizing-content min-h-16 w-full outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-50",
));

let passwordClasses = $derived(cn(
  "dark:bg-input/30 border-input focus-visible:border-ring focus-visible:ring-ring/50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 disabled:bg-input/50 dark:disabled:bg-input/80 h-8 rounded-lg border bg-transparent px-2.5 py-1 text-base transition-colors focus-visible:ring-3 aria-invalid:ring-3 md:text-sm w-full min-w-0 outline-none placeholder:text-muted-foreground disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 flex-1",
));

let passwordToggleClasses = $derived(cn(
  "flex items-center justify-center px-2 text-sm text-muted-foreground hover:text-foreground",
));

let labelClasses = $derived(cn(
  "text-sm font-medium",
));
</script>

<div
    data-a2ui-text-field
    class={["w-full min-w-0", weight !== undefined && weightClasses]}
    style:--a2ui-weight={weight}
    {...commonAttributes(accessibility)}
>
    <div
        class="flex w-full min-w-0 flex-col gap-2"
        data-invalid={isValid === false}
    >
        {#if hasAttributeValue(label)}
            <label id={labelId} class={labelClasses}>{label}</label>
        {/if}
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
        {#if variant === "longText"}
            <textarea
                bind:value={() => value, writeValue}
                disabled={!setValue}
                {placeholder}
                aria-label={accessibility?.label}
                aria-labelledby={labelledBy}
                aria-description={accessibility?.description}
                aria-invalid={isValid === false ? "true" : undefined}
                aria-errormessage={hasErrors ? errorId : undefined}
                data-slot="textarea"
                class={textareaClasses}
            />
        {:else if variant === "obscured"}
            <div
                class="flex min-w-0 items-center gap-2"
                data-slot="password-input"
            >
                <input
                    bind:value={() => value, writeValue}
                    type={visible ? "text" : "password"}
                    disabled={!setValue}
                    {placeholder}
                    aria-label={accessibility?.label}
                    aria-labelledby={labelledBy}
                    aria-description={accessibility?.description}
                    aria-invalid={isValid === false ? "true" : undefined}
                    aria-errormessage={hasErrors ? errorId : undefined}
                    data-slot="password-input-control"
                    class={passwordClasses}
                />
                <button
                    type="button"
                    on:click={() => (visible = !visible)}
                    aria-label={visible ? "Hide password" : "Show password"}
                    class={passwordToggleClasses}
                >
                    {visible ? "Hide" : "Show"}
                </button>
            </div>
        {:else}
            <input
                bind:value={() => value, writeValue}
                type={variant === "number" ? "number" : "text"}
                disabled={!setValue}
                {placeholder}
                aria-label={accessibility?.label}
                aria-labelledby={labelledBy}
                aria-description={accessibility?.description}
                aria-invalid={isValid === false ? "true" : undefined}
                aria-errormessage={hasErrors ? errorId : undefined}
                data-slot="input"
                class={inputClasses}
            />
        {/if}
        {#if hasErrors}
            <ul id={errorId} role="alert" class="text-sm text-destructive">
                {#each validationErrors as error}
                    <li>{error}</li>
                {/each}
            </ul>
        {/if}
    </div>
</div>
