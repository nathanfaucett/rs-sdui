<script lang="ts">
import type { ResolveA2uiProps } from "@a2ui/web_core";
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from "@ui-sdk/svelte/field";
import {
  Slider,
  SliderControl,
  SliderIndicator,
  SliderThumb,
  SliderTrack,
  SliderValue,
} from "@ui-sdk/svelte/slider";
import type { z } from "zod";
import {
  commonAttributes,
  hasAttributeValue,
  type SharedViewProps,
} from "../accessibility.js";
import { weightClasses } from "../layout.js";
import type { sliderSchema } from "./slider.js";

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
let hasAccessibilityLabel = $derived(hasAttributeValue(accessibility?.label));
let step = $derived(
  steps !== undefined && steps > 0 && max > min ? (max - min) / steps : undefined
);

function writeValue(next: number | number[]) {
  if (typeof next === "number") setValue?.(next);
}
</script>

<div
  data-a2ui-slider
  class={["min-w-0", weight !== undefined && weightClasses]}
  style:--a2ui-weight={weight}
  {...commonAttributes(accessibility)}
>
  <Field invalid={isValid === false} class="flex min-w-0 flex-col gap-2">
    {#if hasAttributeValue(accessibility?.description)}
      <FieldDescription id={descriptionId}>{accessibility?.description}</FieldDescription>
    {/if}
    <Slider
      bind:value={() => value, writeValue}
      {min}
      {max}
      {...(step === undefined ? {} : { step })}
      readOnly={!setValue}
    >
      {#if hasAccessibilityLabel}
        <span id={accessibilityLabelId} class="sr-only">{accessibility?.label}</span>
      {/if}
      <div class="flex items-center justify-between gap-2">
        {#if hasAttributeValue(label)}
          <FieldLabel id={labelId}>{label}</FieldLabel>
        {/if}
        <SliderValue />
      </div>
      <SliderControl>
        <SliderTrack><SliderIndicator /></SliderTrack>
        <SliderThumb
          aria-label={accessibility?.label}
          aria-labelledby={hasAccessibilityLabel ? accessibilityLabelId : undefined}
        />
      </SliderControl>
    </Slider>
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
