<script lang="ts">
import {
  Button,
  type ButtonActionDetails,
  type ButtonState,
} from "@ui-sdk/svelte/button";
import type { Snippet } from "svelte";
import type { HTMLButtonAttributes } from "svelte/elements";

type Props = Omit<HTMLButtonAttributes, "children" | "disabled" | "onclick" | "type"> & {
  children?: Snippet;
  disabled?: boolean;
  focusableWhenDisabled?: boolean;
  onclick?: (event: MouseEvent, details: ButtonActionDetails) => unknown;
  pendingAnnouncement?: string;
  type?: "button" | "submit" | "reset";
};

let {
  children: content,
  class: className,
  ...rest
}: Props = $props();
</script>

<Button {...rest} class={["h-9 rounded-md shadow-xs", className]}>
  {#snippet children(_state: ButtonState)}
    {@render content?.()}
  {/snippet}
</Button>
