import type { ResolveA2uiProps } from "@a2ui/web_core";

type ResolvedAccessibility = NonNullable<ResolveA2uiProps<Record<string, never>>["accessibility"]>;

export interface SharedViewProps {
  accessibility?: ResolvedAccessibility | undefined;
}

export const weightClasses = "min-w-0 shrink basis-0 grow-(--a2ui-weight)";

export function hasAttributeValue(value: unknown): boolean {
  return value !== undefined && value !== null && value !== "";
}

export function commonAttributes(accessibility: ResolvedAccessibility | undefined) {
  const hidden = accessibility?.hidden;
  return {
    hidden: hidden === true,
    inert: hidden === true,
    "aria-hidden": typeof hidden === "boolean" ? String(hidden) : undefined,
    "aria-live": accessibility?.live,
  };
}
