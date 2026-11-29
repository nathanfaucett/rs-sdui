import type { ResolveA2uiProps } from "@a2ui/web_core";

type ResolvedAccessibility = NonNullable<ResolveA2uiProps<Record<string, never>>["accessibility"]>;

export interface SharedViewProps {
  accessibility?: ResolvedAccessibility | undefined;
}

export function hasAttributeValue(value: unknown): boolean {
  return value !== undefined && value !== null && value !== "";
}

export function commonAttributes(accessibility: ResolvedAccessibility | undefined) {
  const hidden = accessibility?.hidden;
  return {
    hidden: hidden === true,
    // Inert also removes the subtree from assistive technology without an aria-hidden focus race.
    inert: hidden === true ? true : undefined,
    "aria-live": accessibility?.live,
  };
}
