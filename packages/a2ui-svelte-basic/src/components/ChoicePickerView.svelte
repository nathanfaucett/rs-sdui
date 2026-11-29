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
      class="rounded-(--ui-radius)"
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
          <Toggle value={option.value} class="rounded-full">{option.label}</Toggle>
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
          <Checkbox value={option.value} class="flex items-center gap-2 rounded-(--ui-radius)">
            <CheckboxIndicator><Check aria-hidden="true" /></CheckboxIndicator>
            <span>{option.label}</span>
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
          <Radio value={option.value} class="flex items-center gap-2 rounded-(--ui-radius)">
            <RadioIndicator />
            <span>{option.label}</span>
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
