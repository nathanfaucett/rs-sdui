<script lang="ts">
import { Plus } from "@lucide/svelte";
import { BasicButton } from "@sdui/a2ui-svelte-basic/controls";
import BrowserInstance from "./BrowserInstance.svelte";

let instances = $state([1, 2]);
let nextInstance = 2;

function addInstance() {
  nextInstance += 1;
  instances.push(nextInstance);
}

function removeInstance(id: number) {
  instances = instances.filter((instance) => instance !== id);
}
</script>

<div class="min-h-screen bg-(--ui-background) font-sans text-(--ui-foreground) antialiased">
  <div class="mx-auto flex min-h-screen w-full max-w-7xl flex-col px-4 py-6 sm:px-6 sm:py-8 lg:px-8">
    <header class="flex flex-col gap-6 pb-8 sm:flex-row sm:items-end sm:justify-between">
      <div class="max-w-3xl">
        <div class="mb-3 flex items-center gap-2 text-xs font-semibold tracking-[0.2em] text-(--ui-primary) uppercase">
          <span class="size-2 rounded-full bg-(--ui-primary)" aria-hidden="true"></span>
          Rust + A2UI
        </div>
        <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">One application. Any transport.</h1>
        <p class="mt-3 text-sm leading-6 text-(--ui-muted-foreground) sm:text-base">
          Run the same Rust todo application in a WASM SharedWorker or on the Rust WebSocket server.
          Instances with the same backend and session ID share state; a different ID creates an
          independent runtime.
        </p>
      </div>
      <BasicButton type="button" data-variant="solid" class="shrink-0" onclick={addInstance}>
        <Plus size={16} aria-hidden="true" />
        Add instance
      </BasicButton>
    </header>

    <main id="instances" class="grid flex-1 grid-cols-1 content-start gap-5 lg:grid-cols-2">
      {#each instances as id (id)}
        <BrowserInstance {id} onRemove={() => removeInstance(id)} />
      {/each}
    </main>

    <footer class="pt-6 text-center text-xs text-(--ui-muted-foreground)">
      Standard A2UI JSON · shared Rust sessions · renderer-independent transports
    </footer>
  </div>
</div>
