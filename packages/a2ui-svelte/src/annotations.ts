import type { z } from "zod";

export type JsonSchemaObject = Record<string, unknown>;

export interface A2uiSchemaAnnotation {
  readonly reference?: string;
  readonly definition?: string;
  readonly mixins?: readonly z.ZodType[];
  readonly allOf?: readonly JsonSchemaObject[];
  readonly keywords?: JsonSchemaObject;
  readonly required?: readonly string[];
  readonly closure?: "additionalProperties" | "unevaluatedProperties" | "none";
}

const annotations = new WeakMap<z.core.$ZodType, A2uiSchemaAnnotation>();

export function annotateSchema<const Schema extends z.ZodType>(
  schema: Schema,
  annotation: A2uiSchemaAnnotation
): Schema {
  annotations.set(schema, { ...annotations.get(schema), ...annotation });
  return schema;
}

export function externalReference<const Schema extends z.ZodType>(
  schema: Schema,
  name: string
): Schema {
  return annotateSchema(schema, { reference: name });
}

export function localDefinition<const Schema extends z.ZodType>(
  name: string,
  schema: Schema
): Schema {
  return annotateSchema(schema, { definition: name });
}

export function schemaAnnotation(schema: z.core.$ZodType): A2uiSchemaAnnotation | undefined {
  const lineage: z.core.$ZodType[] = [];
  let current: z.core.$ZodType | undefined = schema;
  while (current) {
    lineage.push(current);
    current = current._zod.parent;
  }
  let merged: A2uiSchemaAnnotation | undefined;
  for (const item of lineage.reverse()) {
    const annotation = annotations.get(item);
    if (annotation) merged = { ...merged, ...annotation };
  }
  return merged;
}

export function mixinReference(schema: z.ZodType, commonTypesUri: string): string {
  const annotation = schemaAnnotation(schema);
  if (annotation?.reference) return `${commonTypesUri}#/$defs/${annotation.reference}`;
  if (annotation?.definition) return `#/$defs/${annotation.definition}`;
  throw new Error("A2UI mixins must have an external reference or local definition annotation");
}

export function objectPropertyNames(schema: z.ZodType): string[] {
  const definition = schema._zod.def;
  const shape = "shape" in definition ? definition.shape : undefined;
  if (!shape || typeof shape !== "object") return [];
  return Object.keys(shape);
}
