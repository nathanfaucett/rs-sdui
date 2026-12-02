import { MessageProcessor } from "@a2ui/web_core";
import { A2uiSurface, type ViewComponent } from "@sdui/a2ui-svelte";
import { basicCatalog } from "@sdui/a2ui-svelte-basic";
import { connectMessageProcessor, type Transport } from "@sdui/web";
import { mount, unmount } from "svelte";
import type { MountedA2ui } from "./mount-types.js";
import { todoCatalog } from "./todo-catalog.js";

/** Mounts one Svelte Basic renderer and a fresh processor for one transport session. */
export function mountSvelteA2ui(
  target: HTMLElement,
  transport: Transport
): MountedA2ui<ViewComponent> {
  let disposed = false;
  let mountedSurfaceId: string | undefined;
  let unmountSurface: (() => void) | undefined;
  const clearSurface = () => {
    const unmountCurrent = unmountSurface;
    unmountSurface = undefined;
    unmountCurrent?.();
    target.replaceChildren();
  };

  const mounted = connectMessageProcessor(transport, (outboundListener) => {
    const processor = new MessageProcessor<ViewComponent>([basicCatalog, todoCatalog], undefined, {
      unifiedOutbound: true,
      outboundListener,
      errorHandler: (error) => console.error("A2UI renderer error", error),
    });

    processor.onSurfaceCreated((surface) => {
      if (disposed) return;

      clearSurface();
      mountedSurfaceId = surface.id;
      const app = mount(A2uiSurface, { target, props: { surface } });
      unmountSurface = () => {
        void unmount(app);
      };
    });

    processor.onSurfaceDeleted((deletedSurfaceId) => {
      if (disposed || deletedSurfaceId !== mountedSurfaceId) return;
      clearSurface();
      mountedSurfaceId = undefined;
    });
    return processor;
  });

  return {
    ...mounted,
    dispose() {
      if (disposed) return;
      disposed = true;
      mountedSurfaceId = undefined;
      clearSurface();
      mounted.processor.dispose();
    },
  };
}
