<script>
import A2uiSurface from "../../dist/A2uiSurface.svelte";

let surface = $state();

export function setSurface(next) {
  surface = next;
}
</script>

<A2uiSurface {surface} />
