<script lang="ts">
import { sanitizeMediaUrl } from "@a2ui/web_core";
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import type { z } from "zod";
import type { audioPlayerSchema } from "./audio-player.js";
import {
  commonAttributes,
  hasAttributeValue,
  type SharedViewProps,
} from "../accessibility.js";
import { weightClasses } from "../layout.js";

type Props = ResolveViewProperties<z.output<typeof audioPlayerSchema>> & SharedViewProps;
let { url, description, weight, accessibility }: Props = $props();

const descriptionId = $props.id();
let safeUrl = $derived(sanitizeMediaUrl(url));
let hasVisibleDescription = $derived(hasAttributeValue(description));
let hasLabel = $derived(hasAttributeValue(accessibility?.label));
let classes = $derived(["flex w-full flex-col gap-1", weight !== undefined && weightClasses]);
</script>

<div
  data-a2ui-audio-player
  class={classes}
  style:--a2ui-weight={weight}
  {...commonAttributes(accessibility)}
>
  {#if hasVisibleDescription}
    <div id={descriptionId} class="text-sm text-muted-foreground">{description}</div>
  {/if}
  <audio
    src={safeUrl}
    controls
    class="w-full"
    aria-label={accessibility?.label}
    aria-labelledby={!hasLabel && hasVisibleDescription ? descriptionId : undefined}
    aria-description={accessibility?.description}
  >
    Your browser does not support the audio tag.
  </audio>
</div>
