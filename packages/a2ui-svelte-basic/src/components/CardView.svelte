<script lang="ts">
import { A2uiNode } from "@sdui/a2ui-svelte";
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import type { z } from "zod";
import type { cardSchema } from "./card.js";
import {
  commonAttributes,
  hasAttributeValue,
  type SharedViewProps,
} from "../accessibility.js";
import { viewNode } from "../component-node.js";
import { weightClasses } from "../layout.js";

type Props = ResolveViewProperties<z.output<typeof cardSchema>> & SharedViewProps;
let { child, weight, accessibility }: Props = $props();
let classes = $derived([
  "min-w-0 rounded-xl border bg-card p-6 text-card-foreground shadow-sm",
  weight !== undefined && weightClasses,
]);
</script>

<div
  data-a2ui-card
  class={classes}
  style:--a2ui-weight={weight}
  {...commonAttributes(accessibility)}
  role={hasAttributeValue(accessibility?.label) ? "region" : undefined}
  aria-label={accessibility?.label}
  aria-description={accessibility?.description}
>
  <A2uiNode node={viewNode(child)} />
</div>
