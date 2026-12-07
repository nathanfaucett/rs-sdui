<script lang="ts">
import type { ResolveA2uiProps } from "@a2ui/web_core";
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from "@ui-sdk/svelte/field";
import { Input } from "@ui-sdk/svelte/input";
import { NumberInput, NumberInputControl } from "@ui-sdk/svelte/number-input";
import {
  PasswordInput,
  PasswordInputControl,
  PasswordInputToggle,
} from "@ui-sdk/svelte/password-input";
import { Textarea } from "@ui-sdk/svelte/textarea";
import type { z } from "zod";
import {
  commonAttributes,
  hasAttributeValue,
  type SharedViewProps,
} from "../accessibility.js";
import { weightClasses } from "../layout.js";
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
</script>

<div
  data-a2ui-text-field
  class={["w-full min-w-0", weight !== undefined && weightClasses]}
  style:--a2ui-weight={weight}
  {...commonAttributes(accessibility)}
>
  <Field invalid={isValid === false} class="flex w-full min-w-0 flex-col gap-2">
    {#if hasAttributeValue(label)}
      <FieldLabel id={labelId}>{label}</FieldLabel>
    {/if}
    {#if hasAttributeValue(accessibility?.label)}
      <span id={accessibilityLabelId} class="sr-only">{accessibility?.label}</span>
    {/if}
    {#if hasAttributeValue(accessibility?.description)}
      <FieldDescription id={descriptionId}>{accessibility?.description}</FieldDescription>
    {/if}
    {#if variant === "longText"}
      <Textarea
        bind:value={() => value, writeValue}
        readOnly={!setValue}
        {placeholder}
        aria-label={accessibility?.label}
        aria-labelledby={labelledBy}
        aria-description={accessibility?.description}
        aria-invalid={isValid === false ? "true" : undefined}
        aria-errormessage={hasErrors ? errorId : undefined}
        class="min-h-20 rounded-md shadow-xs"
      />
    {:else if variant === "number"}
      <NumberInput bind:value={() => numberValue, writeNumber} readOnly={!setValue}>
        <NumberInputControl
          {placeholder}
          aria-label={accessibility?.label}
          aria-labelledby={labelledBy}
          aria-description={accessibility?.description}
          aria-invalid={isValid === false ? "true" : undefined}
          aria-errormessage={hasErrors ? errorId : undefined}
          class="h-9 rounded-md shadow-xs"
        />
      </NumberInput>
    {:else if variant === "obscured"}
      <PasswordInput
        bind:value={() => value, writeValue}
        bind:visible
        readOnly={!setValue}
        class="flex min-w-0 items-center gap-2"
      >
        <PasswordInputControl
          {placeholder}
          aria-label={accessibility?.label}
          aria-labelledby={labelledBy}
          aria-description={accessibility?.description}
          aria-invalid={isValid === false ? "true" : undefined}
          aria-errormessage={hasErrors ? errorId : undefined}
          class="h-9 rounded-md shadow-xs"
        />
        <PasswordInputToggle
          type="button"
          aria-label={visible ? "Hide password" : "Show password"}
        >
          {visible ? "Hide" : "Show"}
        </PasswordInputToggle>
      </PasswordInput>
    {:else}
      <Input
        bind:value={() => value, writeValue}
        readOnly={!setValue}
        {placeholder}
        aria-label={accessibility?.label}
        aria-labelledby={labelledBy}
        aria-description={accessibility?.description}
        aria-invalid={isValid === false ? "true" : undefined}
        aria-errormessage={hasErrors ? errorId : undefined}
        class="h-9 rounded-md shadow-xs"
      />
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
