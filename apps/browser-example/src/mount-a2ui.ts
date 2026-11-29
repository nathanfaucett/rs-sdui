import { Context, type A2uiSurface, type LitComponentApi } from "@a2ui/lit";
import { renderMarkdown } from "@a2ui/markdown-it";
// Registers <a2ui-surface>; type-only imports do not.
import "@a2ui/lit";
import { MessageProcessor } from "@a2ui/web_core";
import { basicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import { ContextProvider } from "@lit/context";
import { connectMessageProcessor, type Transport } from "@sdui/web";
import type { MountedA2ui } from "./mount-types.js";

/**
 * Mounts one Lit transport session.
 *
 * After a connection loss, create a fresh mount before accepting a full snapshot.
 * The official processor rejects createSurface for an existing surface ID.
 */
export function mountA2ui(
  target: HTMLElement,
  surfaceId: string,
  transport: Transport
): MountedA2ui<LitComponentApi> {
  let disposed = false;
  const mounted = connectMessageProcessor(transport, (outboundListener) => {
    const processor = new MessageProcessor<LitComponentApi>([basicCatalog], undefined, {
      unifiedOutbound: true,
      outboundListener,
      errorHandler: (error) => console.error("A2UI renderer error", error),
    });

    processor.onSurfaceCreated((surface) => {
      if (disposed || surface.id !== surfaceId) return;

      const element = document.createElement("a2ui-surface") as A2uiSurface;
      new ContextProvider(element, { context: Context.markdown, initialValue: renderMarkdown });
      element.surface = surface;
      target.replaceChildren(element);
    });

    processor.onSurfaceDeleted((deletedSurfaceId) => {
      if (!disposed && deletedSurfaceId === surfaceId) target.replaceChildren();
    });
    return processor;
  });

  return {
    ...mounted,
    dispose() {
      if (disposed) return;
      disposed = true;
      target.replaceChildren();
      mounted.processor.dispose();
    },
  };
}
