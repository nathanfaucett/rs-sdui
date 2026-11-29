<script lang="ts">
import type { ResolveA2uiProps } from "@a2ui/web_core";
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import { DateInput } from "@ui-sdk/svelte/date-input";
import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from "@ui-sdk/svelte/field";
import { TimeInput } from "@ui-sdk/svelte/time-input";
import type { z } from "zod";
import {
  commonAttributes,
  hasAttributeValue,
  type SharedViewProps,
} from "../accessibility.js";
import { weightClasses } from "../layout.js";
import type { dateTimeInputSchema } from "./date-time-input.js";

type ValidationProps = Pick<
  ResolveA2uiProps<Record<string, never>>,
  "isValid" | "validationErrors" | "validationResults"
>;
type Props = ResolveViewProperties<z.output<typeof dateTimeInputSchema>> &
  SharedViewProps &
  ValidationProps;

type InputMode = "date" | "time" | "datetime" | "none";

function normalizeIso(value: string | undefined, mode: InputMode, bound = false): string | null {
  if (value === undefined || value === "" || mode === "none") return null;
  if (mode === "date") {
    const date = value.includes("T") ? value.split("T")[0] : value;
    return date?.includes("-") ? date.substring(0, 10) : null;
  }
  if (mode === "time") {
    const time = value.includes("T") ? value.split("T")[1] : value;
    return time?.includes(":") ? time.substring(0, 5) : null;
  }
  if (value.includes("T")) {
    const [date, time] = value.split("T");
    if (date !== undefined && date !== "" && time !== undefined && time !== "") {
      return `${date.substring(0, 10)}T${time.substring(0, 5)}`;
    }
  }
  return bound && value.includes("-") ? value.substring(0, 10) : null;
}

let {
  value,
  setValue,
  enableDate = false,
  enableTime = false,
  min,
  max,
  label,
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
let hasAccessibilityLabel = $derived(hasAttributeValue(accessibility?.label));
let mode: InputMode = $derived(
  enableDate ? (enableTime ? "datetime" : "date") : enableTime ? "time" : "none"
);
let controlValue = $derived(normalizeIso(value, mode));
let controlMin = $derived(normalizeIso(min, mode, true) ?? undefined);
let controlMax = $derived(normalizeIso(max, mode, true) ?? undefined);

function writeValue(next: string | null) {
  setValue?.(next ?? "");
}
</script>

<div
  data-a2ui-date-time-input
  class={["min-w-0", weight !== undefined && weightClasses]}
  style:--a2ui-weight={weight}
  {...commonAttributes(accessibility)}
>
  <Field invalid={isValid === false} class="flex min-w-0 flex-col gap-2">
    {#if hasAttributeValue(label)}
      <FieldLabel id={labelId}>{label}</FieldLabel>
    {/if}
    {#if hasAccessibilityLabel}
      <span id={accessibilityLabelId} class="sr-only">{accessibility?.label}</span>
    {/if}
    {#if hasAttributeValue(accessibility?.description)}
      <FieldDescription id={descriptionId}>{accessibility?.description}</FieldDescription>
    {/if}
    {#if enableDate}
      <DateInput
        bind:value={() => controlValue, writeValue}
        granularity={enableTime ? "minute" : "day"}
        {...(controlMin === undefined ? {} : { min: controlMin })}
        {...(controlMax === undefined ? {} : { max: controlMax })}
        readOnly={!setValue}
        data-a2ui-date-input
        aria-label={accessibility?.label}
        aria-labelledby={hasAccessibilityLabel ? accessibilityLabelId : undefined}
        aria-description={accessibility?.description}
        aria-invalid={isValid === false ? "true" : undefined}
        aria-errormessage={hasErrors ? errorId : undefined}
      />
    {:else if enableTime}
      <TimeInput
        bind:value={() => controlValue, writeValue}
        granularity="minute"
        {...(controlMin === undefined ? {} : { min: controlMin })}
        {...(controlMax === undefined ? {} : { max: controlMax })}
        readOnly={!setValue}
        data-a2ui-time-input
        aria-label={accessibility?.label}
        aria-labelledby={hasAccessibilityLabel ? accessibilityLabelId : undefined}
        aria-description={accessibility?.description}
        aria-invalid={isValid === false ? "true" : undefined}
        aria-errormessage={hasErrors ? errorId : undefined}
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
