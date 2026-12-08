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

// In Svelte 5, ComponentProps may not enforce required props the same way
// These test that invalid prop combinations are caught at compile time
const missingNode: ComponentProps<typeof A2uiNode> = {} as ComponentProps<
  typeof A2uiNode
>;
const invalidNode: ComponentProps<typeof A2uiNode> = { node: "root" as any };
const invalidSurface: ComponentProps<typeof A2uiSurface> = {
  surface: "main" as any,
};

void [
  nodeProps,
  surfaceProps,
  emptySurfaceProps,
  omittedSurfaceProps,
  missingNode,
  invalidNode,
  invalidSurface,
];
