<script lang="ts">
import { sanitizeMediaUrl } from "@a2ui/web_core";
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import type { z } from "zod";
import type { videoSchema } from "./video.js";
import { commonAttributes, type SharedViewProps } from "../accessibility.js";
import { weightClasses } from "../layout.js";

type Props = ResolveViewProperties<z.output<typeof videoSchema>> & SharedViewProps;
let { url, posterUrl, weight, accessibility }: Props = $props();

let safeUrl = $derived(sanitizeMediaUrl(url));
let safePosterUrl = $derived(posterUrl === undefined ? undefined : sanitizeMediaUrl(posterUrl));
let classes = $derived(["block h-auto w-full", weight !== undefined && weightClasses]);
</script>

<!-- svelte-ignore a11y_media_has_caption: A2UI Video has no caption-track property. -->
<video
  data-a2ui-video
  src={safeUrl}
  poster={safePosterUrl}
  controls
  class={classes}
  style:--a2ui-weight={weight}
  {...commonAttributes(accessibility)}
  aria-label={accessibility?.label}
  aria-description={accessibility?.description}
>
  Your browser does not support the video tag.
</video>
