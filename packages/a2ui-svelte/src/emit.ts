import { z } from "zod";
import {
  type JsonSchemaObject,
  mixinReference,
  objectPropertyNames,
  schemaAnnotation,
} from "./annotations.js";
import type {
  CatalogComponent,
  CatalogDefinition,
  CatalogFunction,
} from "./catalog-definition.js";

const DRAFT_2020_12 = "https://json-schema.org/draft/2020-12/schema";
const DOCUMENTATION_KEYS = ["description", "default", "examples"] as const;

interface JsonObject extends Record<string, unknown> {
  $schema?: unknown;
  $defs?: unknown;
  anyComponent?: unknown;
  anyFunction?: unknown;
  type?: unknown;
  title?: unknown;
  description?: unknown;
  catalogId?: unknown;
  instructions?: unknown;
  components?: unknown;
  functions?: unknown;
  required?: unknown;
  properties?: unknown;
  allOf?: unknown;
  allowedParents?: unknown;
  allowedChildren?: unknown;
  metadata?: unknown;
  returnType?: unknown;
  unevaluatedProperties?: unknown;
  allowedCallers?: unknown;
  requiresUserActivation?: unknown;
}

function pointerPart(value: string | number): string {
  return String(value).replaceAll("~", "~0").replaceAll("/", "~1");
}

function schemaPath(base: string, path: readonly (string | number)[]): string {
  return path.length === 0
    ? base
    : `${base}/${path.map(pointerPart).join("/")}`;
}

function withoutDocumentSchema(schema: JsonObject): JsonObject {
  const result = { ...schema };
  Reflect.deleteProperty(result, "$schema");
  return result;
}

function documentation(schema: JsonObject): JsonObject {
  const result: JsonObject = {};
  for (const key of DOCUMENTATION_KEYS) {
    if (schema[key] !== undefined) result[key] = schema[key];
  }
  return result;
}

function clearSchema(schema: JsonObject): void {
  for (const key of Object.keys(schema)) Reflect.deleteProperty(schema, key);
}

function isObject(value: unknown): value is JsonObject {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

class Emitter {
  private readonly commonTypesUri: string;
  private readonly definitions = new Map<string, z.core.$ZodType>();

  constructor(definition: CatalogDefinition) {
    this.commonTypesUri = definition.commonTypesUri ?? "common_types.json";
    for (const schema of definition.definitions ?? [])
      this.registerDefinition(schema);
  }

  emit(definition: CatalogDefinition): JsonObject {
    const components: JsonObject = {};
    const functions: JsonObject = {};
    for (const component of definition.components) {
      components[component.name] = this.component(component);
    }
    for (const fn of definition.functions ?? [])
      functions[fn.name] = this.function(fn);

    const defs: JsonObject = {};
    if (definition.components.length > 0) {
      defs.anyComponent = {
        oneOf: definition.components.map((component) => ({
          $ref: `#/components/${pointerPart(component.name)}`,
        })),
        discriminator: { propertyName: "component" },
      };
    }
    if ((definition.functions?.length ?? 0) > 0) {
      defs.anyFunction = {
        oneOf: (definition.functions ?? []).map((fn) => ({
          $ref: `#/functions/${pointerPart(fn.name)}`,
        })),
      };
    }

    for (const [name, schema] of this.definitions) {
      defs[name] = this.convert(schema, `/$defs/${pointerPart(name)}`, name);
    }

    const document: JsonObject = {
      $schema: DRAFT_2020_12,
      $id: definition.schemaId ?? definition.catalogId,
      protocolVersion: "1.0",
    };
    if (definition.title !== undefined) document.title = definition.title;
    if (definition.description !== undefined)
      document.description = definition.description;
    document.catalogId = definition.catalogId;
    if (definition.instructions !== undefined)
      document.instructions = definition.instructions;
    document.components = components;
    if (definition.functions && definition.functions.length > 0)
      document.functions = functions;
    document.$defs = defs;
    return document;
  }

  private registerDefinition(schema: z.core.$ZodType): void {
    const name = schemaAnnotation(schema)?.definition;
    if (!name)
      throw new Error(
        "Catalog definitions must use localDefinition(name, schema)",
      );
    const existing = this.definitions.get(name);
    if (existing && existing !== schema) {
      throw new Error(`Duplicate A2UI local definition "${name}"`);
    }
    this.definitions.set(name, schema);
  }

  private convert(
    schema: z.core.$ZodType,
    basePath: string,
    rootDefinition?: string,
  ): JsonObject {
    const generated = z.toJSONSchema(schema, {
      target: "draft-2020-12",
      io: "input",
      unrepresentable: ({ path, message, zodSchema }) => {
        throw new Error(
          `Cannot emit A2UI schema at ${schemaPath(basePath, path)}: ${message} (${zodSchema._zod.def.type})`,
        );
      },
      override: ({ zodSchema, jsonSchema, path }) => {
        const annotation = schemaAnnotation(zodSchema);
        if (!annotation) return;
        const currentPath = schemaPath(basePath, path);
        const docs = documentation(jsonSchema);
        const isDefinitionRoot =
          rootDefinition !== undefined && path.length === 0;
        const reference = annotation.reference
          ? `${this.commonTypesUri}#/$defs/${annotation.reference}`
          : annotation.definition && !isDefinitionRoot
            ? `#/$defs/${annotation.definition}`
            : undefined;

        if (annotation.definition && !isDefinitionRoot)
          this.registerDefinition(zodSchema);
        if (reference) {
          clearSchema(jsonSchema);
          if (annotation.allOf && annotation.allOf.length > 0) {
            jsonSchema.allOf = [{ $ref: reference }, ...annotation.allOf];
          } else {
            jsonSchema.$ref = reference;
          }
          Object.assign(jsonSchema, docs);
          return;
        }

        if (annotation.allOf && annotation.allOf.length > 0) {
          const existing = Array.isArray(jsonSchema.allOf)
            ? jsonSchema.allOf
            : [];
          jsonSchema.allOf = [...existing, ...annotation.allOf];
        }
        if (annotation.keywords) Object.assign(jsonSchema, annotation.keywords);
        if (annotation.required) jsonSchema.required = [...annotation.required];
        if (annotation.closure) {
          Reflect.deleteProperty(jsonSchema, "additionalProperties");
          Reflect.deleteProperty(jsonSchema, "unevaluatedProperties");
          if (annotation.closure !== "none")
            jsonSchema[annotation.closure] = false;
        }
        if (Object.keys(jsonSchema).length === 0) {
          throw new Error(
            `Cannot emit A2UI schema at ${currentPath}: schema widens to {}`,
          );
        }
      },
    });
    return withoutDocumentSchema(generated);
  }

  private component(component: CatalogComponent): JsonObject {
    const basePath = `/components/${pointerPart(component.name)}`;
    const base = this.convert(component.schema, basePath);
    if (base.type !== "object" || !isObject(base.properties)) {
      throw new Error(
        `Cannot emit A2UI component at ${basePath}: expected an object schema`,
      );
    }
    const annotation = schemaAnnotation(component.schema);
    const mixins = annotation?.mixins ?? [];
    const omitted = new Set(mixins.flatMap(objectPropertyNames));
    const properties = Object.fromEntries(
      Object.entries(base.properties).filter(([name]) => !omitted.has(name)),
    );
    const required = Array.isArray(base.required)
      ? base.required.filter(
          (name): name is string =>
            typeof name === "string" && !omitted.has(name),
        )
      : [];
    const own: JsonObject = {
      ...base,
      properties: { component: { const: component.name }, ...properties },
      required: [
        "component",
        ...required.filter((name) => name !== "component"),
      ],
    };

    const result: JsonObject = {};
    if (typeof base.description === "string")
      result.description = base.description;
    Reflect.deleteProperty(own, "description");
    result.type = "object";
    if (mixins.length > 0) {
      const refs = mixins.map((mixin) => {
        if (schemaAnnotation(mixin)?.definition) this.registerDefinition(mixin);
        return { $ref: mixinReference(mixin, this.commonTypesUri) };
      });
      result.allOf = [...refs, own];
    } else {
      Object.assign(result, own);
    }
    if (component.allowedParents)
      result.allowedParents = [...component.allowedParents];
    if (component.allowedChildren)
      result.allowedChildren = [...component.allowedChildren];
    if (component.metadata) result.metadata = component.metadata;
    return result;
  }

  private function(fn: CatalogFunction): JsonObject {
    const args = this.convert(
      fn.schema,
      `/functions/${pointerPart(fn.name)}/properties/args`,
    );
    const required = Array.isArray(args.required) && args.required.length > 0;
    const result: JsonObject = { type: "object" };
    if (fn.description !== undefined) result.description = fn.description;
    result.returnType = fn.returnType;
    result.properties = {
      "@call": { const: fn.name },
      catalogId: { type: "string" },
      args,
    };
    result.required = required ? ["@call", "args"] : ["@call"];
    result.unevaluatedProperties = false;
    if (fn.allowedCallers !== undefined)
      result.allowedCallers = fn.allowedCallers;
    if (fn.requiresUserActivation !== undefined) {
      result.requiresUserActivation = fn.requiresUserActivation;
    }
    return result;
  }
}

export function emitCatalogJson(definition: CatalogDefinition): JsonObject {
  return new Emitter(definition).emit(definition);
}

export function stringifyCatalogJson(definition: CatalogDefinition): string {
  return `${JSON.stringify(emitCatalogJson(definition), null, 2)}\n`;
}

export type { JsonSchemaObject };
