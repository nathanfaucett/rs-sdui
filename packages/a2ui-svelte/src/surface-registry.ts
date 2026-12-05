import type { MessageProcessor, SurfaceModel } from "@a2ui/web_core";
import { getContext, setContext } from "svelte";
import { SvelteMap } from "svelte/reactivity";
import type { ViewComponent } from "./view.js";

type Processor = MessageProcessor<ViewComponent>;
type Surface = SurfaceModel<ViewComponent>;
type Subscription = { unsubscribe(): void };

const contextKey = Symbol("a2ui-surface-registry");

export class SurfaceRegistry {
  readonly #surfaces = new SvelteMap<string, Surface>();
  readonly #created: Subscription;
  readonly #deleted: Subscription;

  constructor(processor: Processor) {
    for (const [id, surface] of processor.getSurfaces()) this.#surfaces.set(id, surface);
    this.#created = processor.onSurfaceCreated((surface) => {
      this.#surfaces.set(surface.id, surface);
    });
    this.#deleted = processor.onSurfaceDeleted((id) => {
      this.#surfaces.delete(id);
    });
  }

  get(id: string): Surface | undefined {
    return this.#surfaces.get(id);
  }

  dispose(): void {
    this.#created.unsubscribe();
    this.#deleted.unsubscribe();
    this.#surfaces.clear();
  }
}

export function setSurfaceRegistry(registry: SurfaceRegistry): void {
  setContext(contextKey, registry);
}

export function getSurfaceRegistry(): SurfaceRegistry | undefined {
  return getContext(contextKey);
}
