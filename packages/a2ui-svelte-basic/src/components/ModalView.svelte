<script lang="ts">
import { X } from "@lucide/svelte";
import { A2uiNode } from "@sdui/a2ui-svelte";
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import {
  Dialog,
  DialogBackdrop,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogTitle,
  DialogTrigger,
} from "@ui-sdk/svelte/dialog";
import type { z } from "zod";
import {
  commonAttributes,
  hasAttributeValue,
  type SharedViewProps,
} from "../accessibility.js";
import { viewNode } from "../component-node.js";
import { weightClasses } from "../layout.js";
import type { modalSchema } from "./modal.js";

type Props = ResolveViewProperties<z.output<typeof modalSchema>> & SharedViewProps;
let { trigger, content, weight, accessibility }: Props = $props();

let triggerElement: HTMLSpanElement | undefined;
const focusableTrigger =
  'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

function returnFocus() {
  return triggerElement?.querySelector<HTMLElement>(focusableTrigger) ?? triggerElement;
}
</script>

<div
  data-a2ui-modal
  class={["min-w-0", weight !== undefined && weightClasses]}
  style:--a2ui-weight={weight}
  {...commonAttributes(accessibility)}
>
  <Dialog>
    <DialogTrigger>
      {#snippet render({ props })}
        <span
          {...props}
          bind:this={triggerElement}
          data-a2ui-modal-trigger
          class="contents"
          role={undefined}
        >
          <!-- The catalog child owns its native role and tab stop; the SDK handles its bubbled click. -->
          <A2uiNode node={viewNode(trigger)} />
        </span>
      {/snippet}
    </DialogTrigger>
    <DialogBackdrop data-a2ui-modal-backdrop />
    <DialogContent
      data-a2ui-modal-content
      initialFocus="content"
      finalFocus={returnFocus}
      {...commonAttributes(accessibility)}
    >
      {#if hasAttributeValue(accessibility?.label)}
        <DialogTitle class="sr-only">{accessibility?.label}</DialogTitle>
      {/if}
      {#if hasAttributeValue(accessibility?.description)}
        <DialogDescription class="sr-only">{accessibility?.description}</DialogDescription>
      {/if}
      <DialogClose class="absolute right-4 top-4" aria-label="Close dialog">
        <X aria-hidden="true" />
      </DialogClose>
      <div data-a2ui-modal-body class="min-w-0">
        <A2uiNode node={viewNode(content)} />
      </div>
    </DialogContent>
  </Dialog>
</div>
