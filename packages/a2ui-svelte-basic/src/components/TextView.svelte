<script lang="ts">
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import type { z } from "zod";
import { renderSimpleMarkdown } from "../markdown.js";
import type { textSchema } from "./text.js";
import {
  commonAttributes,
  hasAttributeValue,
  type SharedViewProps,
} from "../accessibility.js";
import { weightClasses } from "../layout.js";

type Props = ResolveViewProperties<z.output<typeof textSchema>> & SharedViewProps;
let { text, variant = "body", weight, accessibility }: Props = $props();

const variantClasses = {
  body: "block text-base leading-6 text-inherit",
  caption: "inline text-xs italic text-inherit",
} as const;
let classes = $derived([variantClasses[variant], weight !== undefined && weightClasses]);
let role = $derived(hasAttributeValue(accessibility?.label) ? "note" : undefined);
</script>

{#if variant === "caption"}
  <span
    data-a2ui-text
    class={classes}
    style:--a2ui-weight={weight}
    {...commonAttributes(accessibility)}
    {role}
    aria-label={accessibility?.label}
    aria-description={accessibility?.description}
  ><em>{text}</em></span>
{:else}
  <div
    data-a2ui-text
    class={classes}
    style:--a2ui-weight={weight}
    {...commonAttributes(accessibility)}
    {role}
    aria-label={accessibility?.label}
    aria-description={accessibility?.description}
  >
    {#await renderSimpleMarkdown(text)}
      {text}
    {:then rendered}
      {@html rendered}
    {:catch}
      {text}
    {/await}
  </div>
{/if}
