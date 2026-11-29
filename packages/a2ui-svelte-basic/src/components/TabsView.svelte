<script lang="ts">
import { A2uiNode } from "@sdui/a2ui-svelte";
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import { Tabs, TabsList, TabsPanel, TabsTab } from "@ui-sdk/svelte/tabs";
import type { z } from "zod";
import { commonAttributes, type SharedViewProps } from "../accessibility.js";
import { viewNode } from "../component-node.js";
import { weightClasses } from "../layout.js";
import type { tabsSchema } from "./tabs.js";

type Props = ResolveViewProperties<z.output<typeof tabsSchema>> & SharedViewProps;
let { tabs, weight, accessibility }: Props = $props();

let selectedIndex = $state(0);
let clampedIndex = $derived(Math.max(0, Math.min(selectedIndex, tabs.length - 1)));
let selectedValue = $derived(String(clampedIndex));

$effect(() => {
  if (selectedIndex !== clampedIndex) selectedIndex = clampedIndex;
});

function changeSelection(value: string | null) {
  if (value !== null) selectedIndex = Number(value);
}
</script>

<div
  data-a2ui-tabs
  class={["min-w-0", weight !== undefined && weightClasses]}
  style:--a2ui-weight={weight}
  {...commonAttributes(accessibility)}
>
  <Tabs value={selectedValue} onValueChange={changeSelection}>
    <TabsList
      aria-label={accessibility?.label ?? "Tabs"}
      aria-description={accessibility?.description}
    >
      {#each tabs as tab, index (tab.child.instanceId)}
        <TabsTab value={String(index)}>{tab.title}</TabsTab>
      {/each}
    </TabsList>
    {#each tabs as tab, index (tab.child.instanceId)}
      <TabsPanel value={String(index)} class="min-w-0">
        <A2uiNode node={viewNode(tab.child)} />
      </TabsPanel>
    {/each}
  </Tabs>
</div>
