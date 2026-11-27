<script lang="ts">
import { A2uiNode } from "@sdui/a2ui-svelte";
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import type { z } from "zod";
import type { columnSchema } from "../schemas.js";
import {
  alignClasses,
  commonAttributes,
  hasAttributeValue,
  justifyClasses,
  type SharedViewProps,
  viewNode,
  weightClasses,
} from "../view-shared.js";

type Props = ResolveViewProperties<z.output<typeof columnSchema>> & SharedViewProps;
let { children, justify = "start", align = "stretch", weight, accessibility }: Props = $props();
let classes = $derived([
  "flex w-full flex-col gap-4",
  justifyClasses[justify],
  alignClasses[align],
  weight !== undefined && weightClasses,
]);
</script>

<div
  data-a2ui-column
  class={classes}
  style:--a2ui-weight={weight}
  {...commonAttributes(accessibility)}
  role={hasAttributeValue(accessibility?.label) ? "group" : undefined}
  aria-label={accessibility?.label}
  aria-description={accessibility?.description}
>
  {#each children as child (child.id)}
    <A2uiNode node={viewNode(child)} />
  {/each}
</div>
