<script lang="ts">
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import type { z } from "zod";
import type { operationsTextSchema } from "./operations.js";

type Props = ResolveViewProperties<z.output<typeof operationsTextSchema>>;
let { text, value }: Props = $props();
</script>

<p data-operations-text>{text}: {value}</p>
