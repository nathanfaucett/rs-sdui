<script>
let { action, label } = $props();
</script>

<button type="button" data-action onclick={() => void action()}>{label}</button>
