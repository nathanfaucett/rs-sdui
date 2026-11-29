import type { CatalogComponent } from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { basicDefinition } from "../src/definition.ts";

export interface StoryFixture {
  readonly properties: Record<string, unknown>;
  readonly supportingComponents?: readonly Record<string, unknown>[];
  readonly dataModel?: Record<string, unknown>;
}

export interface GeneratedStory {
  readonly componentName: string;
  readonly fileName: string;
  readonly source: string;
}

interface JsonSchema {
  readonly type?: string;
  readonly enum?: readonly unknown[];
  readonly anyOf?: readonly unknown[];
  readonly oneOf?: readonly unknown[];
  readonly description?: string;
  readonly minimum?: number;
  readonly maximum?: number;
}

const fixtures: Readonly<Record<string, StoryFixture>> = {
  Text: {
    properties: { text: "**Generated** from the Basic schema." },
  },
  Button: {
    properties: {
      child: "buttonLabel",
      action: { event: { name: "save", context: { source: "storybook" } } },
    },
    supportingComponents: [{ id: "buttonLabel", component: "Text", text: "Save changes" }],
  },
  TextField: {
    properties: {
      label: "Display name",
      value: { "@path": "/name" },
      placeholder: "Ada Lovelace",
    },
    dataModel: { name: "Ada" },
  },
};

function pascalCase(value: string): string {
  return value.replace(/(^|[^a-zA-Z0-9])([a-zA-Z0-9])/g, (_match, _separator, character: string) =>
    character.toUpperCase()
  );
}

function propertyKey(key: string): string {
  return /^[a-zA-Z_$][\w$]*$/.test(key) ? key : JSON.stringify(key);
}

function serialize(value: unknown, depth = 0): string {
  if (Array.isArray(value)) {
    if (value.length === 0) return "[]";
    if (value.every((item) => item === null || typeof item !== "object")) {
      return `[${value.map((item) => JSON.stringify(item)).join(", ")}]`;
    }
    const indentation = "  ".repeat(depth + 1);
    return `[\n${value.map((item) => `${indentation}${serialize(item, depth + 1)}`).join(",\n")}\n${"  ".repeat(depth)}]`;
  }
  if (value !== null && typeof value === "object") {
    const entries = Object.entries(value);
    if (entries.length === 0) return "{}";
    const indentation = "  ".repeat(depth + 1);
    return `{\n${entries
      .map(([key, item]) => `${indentation}${propertyKey(key)}: ${serialize(item, depth + 1)}`)
      .join(",\n")}\n${"  ".repeat(depth)}}`;
  }
  return JSON.stringify(value);
}

function controlFor(schema: JsonSchema): Record<string, unknown> {
  if (schema.enum) {
    return { control: "select", options: schema.enum };
  }
  if (schema.anyOf || schema.oneOf || schema.type === "object" || schema.type === "array") {
    return { control: "object" };
  }
  if (schema.type === "number" || schema.type === "integer") {
    if (schema.minimum !== undefined || schema.maximum !== undefined) {
      return {
        control: {
          type: "number",
          ...(schema.minimum === undefined ? {} : { min: schema.minimum }),
          ...(schema.maximum === undefined ? {} : { max: schema.maximum }),
        },
      };
    }
    return { control: "number" };
  }
  if (schema.type === "boolean") return { control: "boolean" };
  if (schema.type === "string") return { control: "text" };
  return { control: "object" };
}

function argTypesFor(component: CatalogComponent): Record<string, unknown> {
  if (!(component.schema instanceof z.ZodObject)) {
    throw new Error(`Storybook component ${component.name} must use an object schema`);
  }
  return Object.fromEntries(
    Object.entries(component.schema.shape).map(([property, propertySchema]) => {
      const schema = z.toJSONSchema(propertySchema, {
        unrepresentable: "any",
      }) as JsonSchema;
      return [
        property,
        {
          ...controlFor(schema),
          ...(schema.description === undefined ? {} : { description: schema.description }),
        },
      ];
    })
  );
}

function generateStory(component: CatalogComponent, fixture: StoryFixture): GeneratedStory {
  const parsed = component.schema.safeParse(fixture.properties);
  if (!parsed.success) {
    for (const issue of parsed.error.issues) {
      const property = issue.path.map(String).join(".") || "<root>";
      throw new Error(
        `Invalid Storybook fixture for ${component.name}.${property}: ${issue.message}. Received ${JSON.stringify(fixture.properties)}`,
        { cause: parsed.error }
      );
    }
    throw new Error(
      `Invalid Storybook fixture for ${component.name}.<root>: ${parsed.error.message}. Received ${JSON.stringify(fixture.properties)}`,
      { cause: parsed.error }
    );
  }
  const baseArgs = parsed.data as Record<string, unknown>;
  const supportingComponents = fixture.supportingComponents ?? [];
  const dataModel = fixture.dataModel ?? {};
  if (!(component.schema instanceof z.ZodObject)) {
    throw new Error(`Storybook component ${component.name} must use an object schema`);
  }
  const variants = Object.entries(component.schema.shape).flatMap(([property, propertySchema]) => {
    const schema = z.toJSONSchema(propertySchema, {
      unrepresentable: "any",
    }) as JsonSchema;
    return (schema.enum ?? []).map((value) => ({ property, value }));
  });
  const stories = variants
    .map(({ property, value }) => {
      const exportName = `${pascalCase(property)}${pascalCase(String(value))}`;
      return `export const ${exportName}: Story = {\n  name: ${JSON.stringify(`${property}: ${String(value)}`)},\n  args: { ...baseArgs, ${propertyKey(property)}: ${JSON.stringify(value)} },\n};`;
    })
    .join("\n\n");
  const source = `// Generated by generate:stories. Do not edit.
import type { Meta, StoryObj } from "@storybook/svelte-vite";
import type { ComponentProps } from "svelte";
import { action } from "storybook/actions";
import SurfaceHarness from "../SurfaceHarness.svelte";

type HarnessProps = ComponentProps<typeof SurfaceHarness> & Record<string, unknown>;

const emitAction = action("a2ui");
const baseArgs: Record<string, unknown> = ${serialize(baseArgs)};
const supportingComponents: readonly Record<string, unknown>[] = ${serialize(supportingComponents)};
const dataModel: Record<string, unknown> = ${serialize(dataModel)};

const meta: Meta<HarnessProps> = {
  title: ${JSON.stringify(`Basic/${component.name}`)},
  argTypes: ${serialize(argTypesFor(component), 1)},
  parameters: { controls: { expanded: true }, layout: "centered" },
  render: (args) => ({
    Component: SurfaceHarness,
    props: {
      component: ${JSON.stringify(component.name)},
      properties: args,
      supportingComponents,
      dataModel,
      onAction: emitAction,
    },
  }),
};

export default meta;
type Story = StoryObj<Record<string, unknown>>;

export const Base: Story = {
  args: { ...baseArgs },
};

${stories}
`;
  return { componentName: component.name, fileName: `${component.name}.stories.ts`, source };
}

export function generateBasicStories(
  storyFixtures: Readonly<Record<string, StoryFixture>> = fixtures
): GeneratedStory[] {
  return basicDefinition.components.flatMap((component) => {
    const fixture = storyFixtures[component.name];
    return fixture ? [generateStory(component, fixture)] : [];
  });
}
