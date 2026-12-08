import type { ComponentNode, SurfaceModel } from "@a2ui/web_core";
import type { ComponentProps } from "svelte";
import type { A2uiNode, A2uiSurface, ViewComponent } from "../dist/index.js";

declare const node: ComponentNode<ViewComponent>;
declare const surface: SurfaceModel<ViewComponent>;

const nodeProps: ComponentProps<typeof A2uiNode> = { node };
const surfaceProps: ComponentProps<typeof A2uiSurface> = { surface };
const emptySurfaceProps: ComponentProps<typeof A2uiSurface> = {
  surface: undefined,
};
const omittedSurfaceProps: ComponentProps<typeof A2uiSurface> = {};

// @ts-expect-error A2uiNode requires a resolved component node.
const missingNode: ComponentProps<typeof A2uiNode> = {};
// @ts-expect-error A2uiNode does not accept a component ID in place of a node.
const invalidNode: ComponentProps<typeof A2uiNode> = { node: "root" };
// @ts-expect-error A2uiSurface accepts only a SurfaceModel or undefined.
const invalidSurface: ComponentProps<typeof A2uiSurface> = { surface: "main" };

void [
  nodeProps,
  surfaceProps,
  emptySurfaceProps,
  omittedSurfaceProps,
  missingNode,
  invalidNode,
  invalidSurface,
];
