<script lang="ts">
import type { ResolveA2uiProps } from "@a2ui/web_core";
import { Check } from "@lucide/svelte";
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import { Checkbox, CheckboxIndicator } from "@ui-sdk/svelte/checkbox";
import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from "@ui-sdk/svelte/field";
import type { z } from "zod";
import {
  commonAttributes,
  hasAttributeValue,
  type SharedViewProps,
} from "../accessibility.js";
import { weightClasses } from "../layout.js";
import type { checkBoxSchema } from "./check-box.js";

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
  hasAttributeValue(accessibility?.label) ? accessibilityLabelId : undefined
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
  <Field invalid={isValid === false} class="flex min-w-0 flex-col gap-2">
    {#if hasAttributeValue(accessibility?.label)}
      <span id={accessibilityLabelId} class="sr-only">{accessibility?.label}</span>
    {/if}
    {#if hasAttributeValue(accessibility?.description)}
      <FieldDescription id={descriptionId}>{accessibility?.description}</FieldDescription>
    {/if}
    <div class="flex items-center gap-2">
      <Checkbox
        bind:checked={() => value, writeValue}
        readOnly={!setValue}
        aria-label={accessibility?.label}
        aria-labelledby={labelledBy}
        aria-description={accessibility?.description}
        aria-invalid={isValid === false ? "true" : undefined}
        aria-errormessage={hasErrors ? errorId : undefined}
        class="rounded-(--ui-radius)"
      >
        <CheckboxIndicator><Check aria-hidden="true" /></CheckboxIndicator>
      </Checkbox>
      <FieldLabel id={labelId}>{label}</FieldLabel>
    </div>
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
