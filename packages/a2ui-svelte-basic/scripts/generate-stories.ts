import type { CatalogComponent } from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { basicDefinition } from "../src/definition.ts";

export interface StoryExample {
  readonly name: string;
  readonly properties?: Record<string, unknown>;
  readonly supportingComponents?: readonly Record<string, unknown>[];
  readonly dataModel?: Record<string, unknown>;
}

export interface StoryFixture {
  readonly properties: Record<string, unknown>;
  readonly supportingComponents?: readonly Record<string, unknown>[];
  readonly dataModel?: Record<string, unknown>;
  readonly examples?: readonly StoryExample[];
}

export interface GeneratedStory {
  readonly componentName: string;
  readonly fileName: string;
  readonly source: string;
}

interface JsonSchema {
  readonly type?: string;
  readonly enum?: readonly unknown[];
  readonly anyOf?: readonly JsonSchema[];
  readonly oneOf?: readonly JsonSchema[];
  readonly description?: string;
  readonly minimum?: number;
  readonly maximum?: number;
}

const fixtures: Readonly<Record<string, StoryFixture>> = {
  Text: {
    properties: { text: "**Generated** from the Basic schema." },
  },
  Image: {
    properties: {
      url: "/media/gallery.svg",
      description: "A2UI Basic gallery placeholder",
    },
  },
  Icon: {
    properties: { name: "home" },
  },
  Video: {
    properties: {
      url: "/media/storybook.webm",
      posterUrl: "/media/gallery.svg",
    },
  },
  AudioPlayer: {
    properties: {
      url: "/media/storybook.wav",
      description: "A short local audio tone",
    },
  },
  Row: {
    properties: { children: ["rowFirst", "rowSecond", "rowThird"] },
  },
  Column: {
    properties: { children: ["columnFirst", "columnSecond", "columnThird"] },
  },
  List: {
    properties: { children: { componentId: "listItem", path: "/items" } },
    supportingComponents: [{ id: "listItem", component: "Text", text: { "@path": "label" } }],
    dataModel: {
      items: [{ label: "First generated item" }, { label: "Second generated item" }],
    },
  },
  Card: {
    properties: { child: "cardContent" },
  },
  Tabs: {
    properties: {
      tabs: [
        { title: "Overview", child: "overviewPanel" },
        { title: "Details", child: "detailsPanel" },
      ],
    },
    supportingComponents: [
      {
        id: "overviewPanel",
        component: "Text",
        text: "Overview panel content",
      },
      { id: "detailsPanel", component: "Text", text: "Details panel content" },
    ],
  },
  Modal: {
    properties: { trigger: "openModal", content: "modalContent" },
    supportingComponents: [
      {
        id: "openModal",
        component: "Button",
        child: "openModalLabel",
        action: {
          event: { name: "open-details", context: { source: "storybook" } },
        },
      },
      { id: "openModalLabel", component: "Text", text: "Open details" },
      { id: "modalContent", component: "Text", text: "Local modal content" },
    ],
  },
  Divider: {
    properties: {},
  },
  Button: {
    properties: {
      child: "buttonLabel",
      action: { event: { name: "save", context: { source: "storybook" } } },
      "@checks": [
        {
          condition: { "@path": "/enabled" },
          message: "Enable the action first",
        },
      ],
    },
    supportingComponents: [{ id: "buttonLabel", component: "Text", text: "Save changes" }],
    dataModel: { enabled: true },
    examples: [{ name: "Validation", dataModel: { enabled: false } }],
  },
  TextField: {
    properties: {
      label: "Display name",
      value: { "@path": "/name" },
      placeholder: "Ada Lovelace",
      "@checks": [
        {
          condition: {
            "@call": "required",
            args: { value: { "@path": "/name" } },
          },
          message: "Display name is required",
        },
      ],
    },
    dataModel: { name: "Ada" },
    examples: [{ name: "Validation", dataModel: { name: "" } }],
  },
  CheckBox: {
    properties: {
      label: "Enable notifications",
      value: { "@path": "/notificationsEnabled" },
      "@checks": [
        {
          condition: { "@path": "/notificationsEnabled" },
          message: "Notifications must be enabled",
        },
      ],
    },
    dataModel: { notificationsEnabled: true },
    examples: [{ name: "Validation", dataModel: { notificationsEnabled: false } }],
  },
  ChoicePicker: {
    properties: {
      label: "Favorite languages",
      options: [
        { label: "Rust", value: "rust" },
        { label: "Svelte", value: "svelte" },
        { label: "TypeScript", value: "typescript" },
      ],
      value: { "@path": "/selectedLanguages" },
      filterable: true,
      "@checks": [
        {
          condition: {
            "@call": "required",
            args: { value: { "@path": "/selectedLanguages" } },
          },
          message: "Choose at least one language",
        },
      ],
    },
    dataModel: { selectedLanguages: ["svelte"] },
    examples: [{ name: "Validation", dataModel: { selectedLanguages: [] } }],
  },
  Slider: {
    properties: {
      label: "Completion",
      min: 0,
      max: 100,
      steps: 10,
      value: { "@path": "/completion" },
      "@checks": [
        {
          condition: { "@path": "/completion" },
          message: "Completion must be greater than zero",
        },
      ],
    },
    dataModel: { completion: 40 },
    examples: [{ name: "Validation", dataModel: { completion: 0 } }],
  },
  DateTimeInput: {
    properties: {
      label: "Appointment",
      value: { "@path": "/appointment" },
      enableDate: true,
      enableTime: true,
      min: "2026-06-01T09:00",
      max: "2026-06-30T17:30",
      "@checks": [
        {
          condition: {
            "@call": "required",
            args: { value: { "@path": "/appointment" } },
          },
          message: "Appointment is required",
        },
      ],
    },
    dataModel: { appointment: "2026-06-15T10:30" },
    examples: [{ name: "Validation", dataModel: { appointment: "" } }],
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

function childLabel(id: string): string {
  const label = id.replace(/([a-z0-9])([A-Z])/g, "$1 $2").replace(/[-_]+/g, " ");
  return `${label.charAt(0).toUpperCase()}${label.slice(1)}`;
}

function supportingComponentsFor(
  properties: Record<string, unknown>,
  fixture: StoryFixture
): readonly Record<string, unknown>[] {
  const supporting = [...(fixture.supportingComponents ?? [])];
  const supportedIds = new Set(supporting.map(({ id }) => id));
  const { child, children } = properties;
  const childIds = [
    ...(typeof child === "string" ? [child] : []),
    ...(Array.isArray(children)
      ? children.filter((child): child is string => typeof child === "string")
      : []),
  ];
  for (const id of childIds) {
    if (!supportedIds.has(id)) {
      supporting.push({ id, component: "Text", text: childLabel(id) });
      supportedIds.add(id);
    }
  }
  return supporting;
}

function enumValues(schema: JsonSchema): readonly unknown[] {
  if (schema.enum) return schema.enum;
  return [...(schema.anyOf ?? []), ...(schema.oneOf ?? [])].flatMap((branch) => enumValues(branch));
}

function parseProperties(
  component: CatalogComponent,
  properties: Record<string, unknown>
): Record<string, unknown> {
  const parsed = component.schema.safeParse(properties);
  if (!parsed.success) {
    for (const issue of parsed.error.issues) {
      const property = issue.path.map(String).join(".") || "<root>";
      throw new Error(
        `Invalid Storybook fixture for ${component.name}.${property}: ${issue.message}. Received ${JSON.stringify(properties)}`,
        { cause: parsed.error }
      );
    }
    throw new Error(
      `Invalid Storybook fixture for ${component.name}.<root>: ${parsed.error.message}. Received ${JSON.stringify(properties)}`,
      { cause: parsed.error }
    );
  }
  return parsed.data as Record<string, unknown>;
}

function generateStory(component: CatalogComponent, fixture: StoryFixture): GeneratedStory {
  const baseArgs = parseProperties(component, fixture.properties);
  const supportingComponents = supportingComponentsFor(baseArgs, fixture);
  const dataModel = fixture.dataModel ?? {};
  if (!(component.schema instanceof z.ZodObject)) {
    throw new Error(`Storybook component ${component.name} must use an object schema`);
  }
  const variants = Object.entries(component.schema.shape).flatMap(([property, propertySchema]) => {
    const schema = z.toJSONSchema(propertySchema, {
      unrepresentable: "any",
    }) as JsonSchema;
    return enumValues(schema).map((value) => ({ property, value }));
  });
  const variantStories = variants.map(({ property, value }) => {
    const exportName = `${pascalCase(property)}${pascalCase(String(value))}`;
    return `export const ${exportName}: Story = {\n  name: ${JSON.stringify(`${property}: ${String(value)}`)},\n  args: { ...baseArgs, ${propertyKey(property)}: ${JSON.stringify(value)} },\n};`;
  });
  const examples = (fixture.examples ?? []).map((example) => {
    const exportName = pascalCase(example.name);
    const variableName = `${exportName.charAt(0).toLowerCase()}${exportName.slice(1)}`;
    const properties = parseProperties(component, {
      ...fixture.properties,
      ...example.properties,
    });
    const inheritedSupporting = example.supportingComponents ?? fixture.supportingComponents;
    const supporting = supportingComponentsFor(properties, {
      properties,
      ...(inheritedSupporting === undefined ? {} : { supportingComponents: inheritedSupporting }),
    });
    const exampleDataModel = example.dataModel ?? fixture.dataModel ?? {};
    return {
      declarations: `const ${variableName}SupportingComponents: readonly Record<string, unknown>[] = ${serialize(supporting)};\nconst ${variableName}DataModel: Record<string, unknown> = ${serialize(exampleDataModel)};`,
      source: `export const ${exportName}: Story = {\n  name: ${JSON.stringify(example.name)},\n  args: ${serialize(properties, 1)},\n  parameters: { harness: { supportingComponents: ${variableName}SupportingComponents, dataModel: ${variableName}DataModel } },\n};`,
    };
  });
  const stories = [
    `export const Base: Story = {\n  args: { ...baseArgs },\n};`,
    ...variantStories,
    ...examples.map((example) => example.source),
  ].join("\n\n");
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
${examples.map((example) => example.declarations).join("\n")}

const renderSurface = (
  args: Record<string, unknown>,
  storySupportingComponents: readonly Record<string, unknown>[] = supportingComponents,
  storyDataModel: Record<string, unknown> = dataModel
) => ({
  Component: SurfaceHarness,
  props: {
    component: ${JSON.stringify(component.name)},
    properties: args,
    supportingComponents: storySupportingComponents,
    dataModel: storyDataModel,
    onAction: emitAction,
  },
});

const meta: Meta<HarnessProps> = {
  title: ${JSON.stringify(`Basic/${component.name}`)},
  argTypes: ${serialize(argTypesFor(component), 1)},
  parameters: { controls: { expanded: true }, layout: "centered" },
  render: (args, { parameters }) =>
    renderSurface(
      args,
      parameters["harness"]?.supportingComponents ?? supportingComponents,
      parameters["harness"]?.dataModel ?? dataModel
    ),
};

export default meta;
type Story = StoryObj<Record<string, unknown>>;

${stories}
`;
  return {
    componentName: component.name,
    fileName: `${component.name}.stories.ts`,
    source,
  };
}

export function generateBasicStories(
  storyFixtures: Readonly<Record<string, StoryFixture>> = fixtures
): GeneratedStory[] {
  return basicDefinition.components.flatMap((component) => {
    const fixture = storyFixtures[component.name];
    return fixture ? [generateStory(component, fixture)] : [];
  });
}
