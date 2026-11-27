<script>
let { view, props } = $props();
let updatedProps = $state();

export function update(nextProps) {
  updatedProps = nextProps;
}

let currentProps = $derived(updatedProps ?? props);
let View = $derived(view);
</script>

<View {...currentProps} />
