<script lang="ts">
import { A2uiNode } from "@sdui/a2ui-svelte";
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import type { z } from "zod";
import type { listSchema } from "./list.js";
import { commonAttributes, type SharedViewProps } from "../accessibility.js";
import { viewNode } from "../component-node.js";
import { alignClasses, weightClasses } from "../layout.js";

type Props = ResolveViewProperties<z.output<typeof listSchema>> & SharedViewProps;
let { children, direction = "vertical", align = "stretch", weight, accessibility }: Props = $props();

const directionClasses = {
  vertical: "flex-col gap-2 overflow-y-auto",
  horizontal: "flex-row gap-4 overflow-x-auto",
} as const;
let visibleChildren = $derived(children.filter((child) => child.state === "resolved"));
let classes = $derived([
  "flex",
  directionClasses[direction],
  alignClasses[align],
  weight !== undefined && weightClasses,
]);
</script>

<!-- svelte-ignore a11y_role_supports_aria_props: A2UI requires aria-description on lists. -->
<div
  data-a2ui-list
  role="list"
  class={classes}
  style:--a2ui-weight={weight}
  {...commonAttributes(accessibility)}
  aria-label={accessibility?.label}
  aria-description={accessibility?.description}
>
  {#each visibleChildren as child (child.id)}
    <div role="listitem" class="min-w-0">
      <A2uiNode node={viewNode(child)} />
    </div>
  {/each}
</div>
