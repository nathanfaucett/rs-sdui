<script module>
export const mounts = [];
</script>

<script>
  import { onMount } from "svelte";

  let { text } = $props();
  let local = $state(0);
  let instance = $state(0);

  onMount(() => {
    mounts.push(mounts.length + 1);
    instance = mounts.length;
  });
</script>

<button type="button" data-state onclick={() => (local += 1)}>
  {instance}:{local}:{text}
</button>
