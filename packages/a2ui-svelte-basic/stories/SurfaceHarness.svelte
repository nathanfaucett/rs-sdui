<script lang="ts">
import { MessageProcessor, type SurfaceModel } from "@a2ui/web_core";
import { A2uiSurface, type ViewComponent } from "@sdui/a2ui-svelte";
import { basicCatalog, CATALOG_ID } from "../src/runtime.js";

interface Props {
  component: string;
  componentId?: string;
  properties: Record<string, unknown>;
  supportingComponents?: readonly Record<string, unknown>[];
  dataModel?: Record<string, unknown>;
  onAction: (action: unknown) => void;
}

let {
  component,
  componentId = "root",
  properties,
  supportingComponents = [],
  dataModel = {},
  onAction,
}: Props = $props();
let surface = $state<SurfaceModel<ViewComponent>>();

$effect(() => {
  const processor = new MessageProcessor<ViewComponent>([basicCatalog], onAction);
  try {
    processor.processMessages({
      version: "1.0",
      createSurface: {
        surfaceId: "storybook",
        catalogId: CATALOG_ID,
        components: [
          { id: componentId, component, ...structuredClone(properties) },
          ...structuredClone(supportingComponents),
        ],
        dataModel: structuredClone(dataModel),
      },
    });
    surface = processor.getSurface("storybook");
  } catch (error) {
    processor.dispose();
    surface = undefined;
    throw error;
  }

  return () => {
    processor.dispose();
    surface = undefined;
  };
});
</script>

<A2uiSurface {surface} />
