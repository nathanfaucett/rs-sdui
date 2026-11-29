<script lang="ts">
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import { Separator } from "@ui-sdk/svelte/separator";
import type { z } from "zod";
import type { dividerSchema } from "../schemas.js";
import { commonAttributes, type SharedViewProps, weightClasses } from "../view-shared.js";

type Props = ResolveViewProperties<z.output<typeof dividerSchema>> & SharedViewProps;
let { axis = "horizontal", weight, accessibility }: Props = $props();

const wrapperClasses = {
  horizontal: "w-full",
  vertical: "h-full self-stretch",
} as const;
const separatorClasses = {
  horizontal: "block h-px w-full bg-border",
  vertical: "block h-full w-px bg-border",
} as const;
let classes = $derived([wrapperClasses[axis], weight !== undefined && weightClasses]);
</script>

<div
  data-a2ui-divider
  class={classes}
  style:--a2ui-weight={weight}
  {...commonAttributes(accessibility)}
>
  <Separator
    orientation={axis}
    class={separatorClasses[axis]}
    aria-label={accessibility?.label}
    aria-description={accessibility?.description}
  />
</div>
