<script lang="ts">
import { sanitizeMediaUrl } from "@a2ui/web_core";
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import type { z } from "zod";
import type { imageSchema } from "./image.js";
import { commonAttributes, type SharedViewProps } from "../accessibility.js";
import { weightClasses } from "../layout.js";

type Props = ResolveViewProperties<z.output<typeof imageSchema>> & SharedViewProps;
let { url, description, fit = "fill", variant = "mediumFeature", weight, accessibility }: Props =
  $props();

const fitClasses = {
  contain: "object-contain",
  cover: "object-cover",
  fill: "object-fill",
  none: "object-none",
  scaleDown: "object-scale-down",
} as const;
const variantClasses = {
  icon: "size-6",
  avatar: "size-10 rounded-full",
  smallFeature: "h-auto w-24 max-w-24",
  mediumFeature: "h-auto w-64 max-w-full",
  largeFeature: "h-auto w-96 max-h-96",
  header: "h-48 w-full",
} as const;
let safeUrl = $derived(sanitizeMediaUrl(url));
let classes = $derived([
  "block max-w-full",
  fitClasses[fit],
  variantClasses[variant],
  weight !== undefined && weightClasses,
]);
</script>

<!-- svelte-ignore a11y_role_supports_aria_props_implicit: A2UI requires aria-description on media. -->
<img
  data-a2ui-image
  src={safeUrl}
  alt={accessibility?.label ?? description ?? ""}
  class={classes}
  style:--a2ui-weight={weight}
  {...commonAttributes(accessibility)}
  aria-description={accessibility?.description}
/>
