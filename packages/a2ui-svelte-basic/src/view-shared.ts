import type { ComponentNode, ResolveA2uiProps } from "@a2ui/web_core";
import type { ViewComponent } from "@sdui/a2ui-svelte";

type ResolvedAccessibility = NonNullable<ResolveA2uiProps<Record<string, never>>["accessibility"]>;

export interface SharedViewProps {
  accessibility?: ResolvedAccessibility | undefined;
}

export const weightClasses = "min-w-0 shrink basis-0 grow-(--a2ui-weight)";

export const justifyClasses = {
  start: "justify-start",
  center: "justify-center",
  end: "justify-end",
  spaceBetween: "justify-between",
  spaceAround: "justify-around",
  spaceEvenly: "justify-evenly",
  stretch: "justify-stretch",
} as const;

export const alignClasses = {
  start: "items-start",
  center: "items-center",
  end: "items-end",
  stretch: "items-stretch",
} as const;

export function hasAttributeValue(value: unknown): boolean {
  return value !== undefined && value !== null && value !== "";
}

export function commonAttributes(accessibility: ResolvedAccessibility | undefined) {
  const hidden = accessibility?.hidden;
  return {
    hidden: hidden === true,
    inert: hidden === true ? true : undefined,
    "aria-hidden": typeof hidden === "boolean" ? hidden : undefined,
    "aria-live": accessibility?.live,
  };
}

export function viewNode(node: ComponentNode): ComponentNode<ViewComponent> {
  // Runtime catalog construction attaches a Svelte view to every implementation.
  return node as ComponentNode<ViewComponent>;
}
