import { isComponentNode, isWritable, type NodeProps, ResolvedBinding } from "@a2ui/web_core";

function setterName(key: string): string {
  return `set${key.charAt(0).toUpperCase()}${key.slice(1)}`;
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  if (typeof value !== "object" || value === null) return false;
  const prototype = Object.getPrototypeOf(value);
  return prototype === Object.prototype || prototype === null;
}

function convert(value: unknown): unknown {
  if (value instanceof ResolvedBinding) return convert(value.value);
  if (isComponentNode(value)) return value;
  if (Array.isArray(value)) return value.map(convert);
  if (isPlainObject(value)) return convertObject(value);
  return value;
}

function convertObject(input: Record<string, unknown>): Record<string, unknown> {
  const output: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(input)) {
    if (value instanceof ResolvedBinding) {
      output[key] = convert(value.value);
      if (isWritable(value)) {
        output[setterName(key)] = (next: unknown) => value.set(next);
      }
    } else {
      output[key] = convert(value);
    }
  }
  return output;
}

export function toViewProps<Props extends Record<string, unknown> = Record<string, unknown>>(
  props: NodeProps
): Props {
  return convertObject(props) as Props;
}
