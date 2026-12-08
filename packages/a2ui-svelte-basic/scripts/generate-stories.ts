import { DataModel } from "@a2ui/web_core";
import type { CatalogComponent } from "@sdui/a2ui-svelte/authoring";
import { emitCatalogJson } from "@sdui/a2ui-svelte/catalog-json";
import { z } from "zod";
import { basicDefinition } from "../src/definitions.ts";

export interface StoryHarnessRecipe {
  readonly componentId?: string;
  readonly supportingComponents?: readonly Record<string, unknown>[];
  readonly dataModel?: Record<string, unknown>;
}

export interface StoryExample extends StoryHarnessRecipe {
  readonly name: string;
  readonly properties?: Record<string, unknown>;
}

export interface StoryFixture extends StoryHarnessRecipe {
  readonly properties: Record<string, unknown>;
  readonly layout?: "centered" | "fullscreen" | "padded";
  readonly variants?: Readonly<
    Record<string, Readonly<Record<string, StoryHarnessRecipe>>>
  >;
  readonly examples?: readonly StoryExample[];
}

export interface GeneratedStory {
  readonly componentName: string;
  readonly fileName: string;
  readonly source: string;
}

interface JsonSchema {
  readonly $ref?: string;
  readonly type?: string;
  readonly enum?: readonly unknown[];
  readonly anyOf?: readonly JsonSchema[];
  readonly oneOf?: readonly JsonSchema[];
  readonly allOf?: readonly JsonSchema[];
  readonly properties?: Readonly<Record<string, JsonSchema>>;
  readonly description?: string;
  readonly minimum?: number;
  readonly maximum?: number;
}

export const basicStoryFixtures: Readonly<Record<string, StoryFixture>> = {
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
    layout: "fullscreen",
    properties: { children: ["rowFirst", "rowSecond", "rowThird"] },
  },
  Column: {
    layout: "fullscreen",
    componentId: "column",
    properties: {
      children: ["columnFirst", "columnSecond", "columnThird"],
      weight: 1,
    },
    supportingComponents: [
      { id: "root", component: "Row", children: ["column", "columnSpacer"] },
      {
        id: "columnSpacer",
        component: "Image",
        url: "/media/gallery.svg",
        description: "Column height fixture",
        fit: "cover",
        variant: "header",
        weight: 1,
      },
    ],
  },
  List: {
    properties: { children: { componentId: "listItem", path: "/items" } },
    supportingComponents: [
      { id: "listItem", component: "Text", text: { "@path": "label" } },
    ],
    dataModel: {
      items: [
        { label: "First generated item" },
        { label: "Second generated item" },
      ],
    },
  },
  Card: {
    properties: { child: "cardContent" },
  },
  Tabs: {
    layout: "fullscreen",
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
    layout: "fullscreen",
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
    layout: "fullscreen",
    properties: {},
    variants: {
      axis: {
        vertical: {
          componentId: "divider",
          supportingComponents: [
            {
              id: "root",
              component: "Row",
              children: ["dividerBefore", "divider", "dividerAfter"],
            },
            { id: "dividerBefore", component: "Text", text: "Before divider" },
            { id: "dividerAfter", component: "Text", text: "After divider" },
          ],
        },
      },
    },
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
    supportingComponents: [
      { id: "buttonLabel", component: "Text", text: "Save changes" },
    ],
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
    variants: { variant: { number: { dataModel: { name: "42" } } } },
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
    examples: [
      { name: "Validation", dataModel: { notificationsEnabled: false } },
    ],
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
  return value.replace(
    /(^|[^a-zA-Z0-9])([a-zA-Z0-9])/g,
    (_match, _separator, character: string) => character.toUpperCase(),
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
      .map(
        ([key, item]) =>
          `${indentation}${propertyKey(key)}: ${serialize(item, depth + 1)}`,
      )
      .join(",\n")}\n${"  ".repeat(depth)}}`;
  }
  return JSON.stringify(value);
}

function bindingPath(value: unknown): string | undefined {
  if (value === null || typeof value !== "object" || Array.isArray(value))
    return undefined;
  const path = (value as Record<string, unknown>)["@path"];
  return typeof path === "string" ? path : undefined;
}

function controlArgsFor(
  properties: Record<string, unknown>,
  dataModel: Record<string, unknown>,
): Record<string, unknown> {
  const model = new DataModel(dataModel);
  const args = Object.fromEntries(
    Object.entries(properties).map(([property, value]) => {
      const path = bindingPath(value);
      return [property, path === undefined ? value : model.get(path)];
    }),
  );
  model.dispose();
  return args;
}

function controlArgsSource(
  properties: Record<string, unknown>,
  dataModel: Record<string, unknown>,
  exclude?: string,
): string {
  return Object.entries(controlArgsFor(properties, dataModel))
    .filter(
      ([property]) =>
        property !== exclude && bindingPath(properties[property]) !== undefined,
    )
    .map(
      ([property, value]) =>
        `, ${propertyKey(property)}: ${JSON.stringify(value)}`,
    )
    .join("");
}

function controlFor(schema: JsonSchema): Record<string, unknown> {
  if (schema.enum) {
    return { control: "select", options: schema.enum };
  }
  const literal = [...(schema.anyOf ?? []), ...(schema.oneOf ?? [])].find(
    (candidate) =>
      candidate.type === "string" ||
      candidate.type === "number" ||
      candidate.type === "integer" ||
      candidate.type === "boolean",
  );
  if (literal) return controlFor(literal);
  if (
    schema.anyOf ||
    schema.oneOf ||
    schema.type === "object" ||
    schema.type === "array"
  ) {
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

const catalogDocument = emitCatalogJson(basicDefinition) as unknown as {
  readonly components: Readonly<Record<string, JsonSchema>>;
  readonly $defs: Readonly<Record<string, JsonSchema>>;
};

function catalogDescription(
  componentName: string,
  property: string,
): string | undefined {
  const component = catalogDocument.components[componentName];
  if (!component) return undefined;
  for (const candidate of [component, ...(component.allOf ?? [])]) {
    let schema = candidate.properties?.[property];
    if (schema?.$ref?.startsWith("#/$defs/")) {
      schema = catalogDocument.$defs[schema.$ref.slice("#/$defs/".length)];
    }
    if (schema?.description !== undefined) return schema.description;
  }
  return undefined;
}

function argTypesFor(component: CatalogComponent): Record<string, unknown> {
  if (!(component.schema instanceof z.ZodObject)) {
    throw new Error(
      `Storybook component ${component.name} must use an object schema`,
    );
  }
  return Object.fromEntries(
    Object.entries(component.schema.shape).map(([property, propertySchema]) => {
      const schema = z.toJSONSchema(propertySchema, {
        unrepresentable: "any",
      }) as JsonSchema;
      const description =
        schema.description ?? catalogDescription(component.name, property);
      return [
        property,
        {
          ...controlFor(schema),
          ...(description === undefined ? {} : { description }),
        },
      ];
    }),
  );
}

function childLabel(id: string): string {
  const label = id
    .replace(/([a-z0-9])([A-Z])/g, "$1 $2")
    .replace(/[-_]+/g, " ");
  return `${label.charAt(0).toUpperCase()}${label.slice(1)}`;
}

function supportingComponentsFor(
  componentName: string,
  properties: Record<string, unknown>,
  explicitSupporting: readonly Record<string, unknown>[] = [],
): readonly Record<string, unknown>[] {
  const supporting = [...explicitSupporting];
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
  return supporting.map((support) =>
    parseSupportingComponent(componentName, support),
  );
}

function enumValues(schema: JsonSchema): readonly unknown[] {
  if (schema.enum) return schema.enum;
  return [...(schema.anyOf ?? []), ...(schema.oneOf ?? [])].flatMap((branch) =>
    enumValues(branch),
  );
}

function parseProperties(
  component: CatalogComponent,
  properties: Record<string, unknown>,
  supporting?: { readonly owner: string; readonly id: string },
): Record<string, unknown> {
  const location = supporting
    ? `${supporting.owner} supporting ${supporting.id} (${component.name})`
    : component.name;
  const parsed = component.schema.safeParse(properties);
  if (!parsed.success) {
    for (const issue of parsed.error.issues) {
      const property = issue.path.map(String).join(".") || "<root>";
      throw new Error(
        `Invalid Storybook fixture for ${location}.${property}: ${issue.message}. Received ${JSON.stringify(properties)}`,
        { cause: parsed.error },
      );
    }
    throw new Error(
      `Invalid Storybook fixture for ${location}.<root>: ${parsed.error.message}. Received ${JSON.stringify(properties)}`,
      { cause: parsed.error },
    );
  }
  return parsed.data as Record<string, unknown>;
}

function parseSupportingComponent(
  owner: string,
  support: Record<string, unknown>,
): Record<string, unknown> {
  const { id, component: componentName, ...properties } = support;
  if (typeof id !== "string") {
    throw new Error(
      `Invalid Storybook fixture for ${owner} supporting <unknown>.id: expected a string`,
    );
  }
  if (typeof componentName !== "string") {
    throw new Error(
      `Invalid Storybook fixture for ${owner} supporting ${id}.component: expected a string`,
    );
  }
  const component = basicDefinition.components.find(
    (candidate) => candidate.name === componentName,
  );
  if (!component) {
    throw new Error(
      `Invalid Storybook fixture for ${owner} supporting ${id}.component: unknown component ${componentName}`,
    );
  }
  return {
    id,
    component: componentName,
    ...parseProperties(component, properties, { owner, id }),
  };
}

function generateStory(
  component: CatalogComponent,
  fixture: StoryFixture,
): GeneratedStory {
  const baseProperties = parseProperties(component, fixture.properties);
  const dataModel = fixture.dataModel ?? {};
  const baseArgs = controlArgsFor(baseProperties, dataModel);
  const supportingComponents = supportingComponentsFor(
    component.name,
    baseProperties,
    fixture.supportingComponents,
  );
  const variantHarness = Object.fromEntries(
    Object.entries(fixture.variants ?? {}).map(([property, recipes]) => [
      property,
      Object.fromEntries(
        Object.entries(recipes).map(([value, recipe]) => {
          const properties = parseProperties(component, {
            ...baseProperties,
            [property]: value,
          });
          return [
            value,
            {
              ...(recipe.componentId === undefined
                ? {}
                : { componentId: recipe.componentId }),
              ...(recipe.supportingComponents === undefined
                ? {}
                : {
                    supportingComponents: supportingComponentsFor(
                      component.name,
                      properties,
                      recipe.supportingComponents,
                    ),
                  }),
              ...(recipe.dataModel === undefined
                ? {}
                : { dataModel: recipe.dataModel }),
            },
          ];
        }),
      ),
    ]),
  );
  if (!(component.schema instanceof z.ZodObject)) {
    throw new Error(
      `Storybook component ${component.name} must use an object schema`,
    );
  }
  const variants = Object.entries(component.schema.shape).flatMap(
    ([property, propertySchema]) => {
      const schema = z.toJSONSchema(propertySchema, {
        unrepresentable: "any",
      }) as JsonSchema;
      return enumValues(schema).map((value) => ({ property, value }));
    },
  );
  const variantStories = variants.map(({ property, value }) => {
    const exportName = `${pascalCase(property)}${pascalCase(String(value))}`;
    const recipe = fixture.variants?.[property]?.[String(value)];
    const recipeArgs =
      recipe?.dataModel === undefined
        ? ""
        : controlArgsSource(
            { ...baseProperties, [property]: value },
            recipe.dataModel,
            property,
          );
    return `export const ${exportName}: Story = {\n  name: ${JSON.stringify(`${property}: ${String(value)}`)},\n  args: { ...baseArgs, ${propertyKey(property)}: ${JSON.stringify(value)}${recipeArgs} },\n};`;
  });
  const examples = (fixture.examples ?? []).map((example) => {
    const exportName = pascalCase(example.name);
    const variableName = `${exportName.charAt(0).toLowerCase()}${exportName.slice(1)}`;
    const properties = parseProperties(component, {
      ...fixture.properties,
      ...example.properties,
    });
    const inheritedSupporting =
      example.supportingComponents ?? fixture.supportingComponents;
    const supporting = supportingComponentsFor(
      component.name,
      properties,
      inheritedSupporting,
    );
    const exampleDataModel = example.dataModel ?? fixture.dataModel ?? {};
    const args = controlArgsFor(properties, exampleDataModel);
    return {
      declarations: `const ${variableName}Properties: Record<string, unknown> = ${serialize(properties)};\nconst ${variableName}Args: Record<string, unknown> = ${serialize(args)};\nconst ${variableName}SupportingComponents: readonly Record<string, unknown>[] = ${serialize(supporting)};\nconst ${variableName}DataModel: Record<string, unknown> = ${serialize(exampleDataModel)};`,
      source: `export const ${exportName}: Story = {\n  name: ${JSON.stringify(example.name)},\n  args: { ...${variableName}Args },\n  parameters: { harness: { properties: ${variableName}Properties, supportingComponents: ${variableName}SupportingComponents, dataModel: ${variableName}DataModel } },\n};`,
    };
  });
  const stories = [
    `export const Base: Story = {\n  args: { ...baseArgs },\n};`,
    ...variantStories,
    ...examples.map((example) => example.source),
  ].join("\n\n");
  const source = `// Generated by generate:stories. Do not edit.
import { DataModel } from "@a2ui/web_core";
import type { Meta, StoryObj } from "@storybook/svelte-vite";
import type { ComponentProps } from "svelte";
import { action } from "storybook/actions";
import SurfaceHarness from "../SurfaceHarness.svelte";

type HarnessProps = ComponentProps<typeof SurfaceHarness> & Record<string, unknown>;

const emitAction = action("a2ui");
const baseProperties: Record<string, unknown> = ${serialize(baseProperties)};
const baseArgs: Record<string, unknown> = ${serialize(baseArgs)};
const supportingComponents: readonly Record<string, unknown>[] = ${serialize(supportingComponents)};
const dataModel: Record<string, unknown> = ${serialize(dataModel)};
${examples.map((example) => example.declarations).join("\n")}

type HarnessRecipe = {
  componentId: string;
  properties: Record<string, unknown>;
  supportingComponents: readonly Record<string, unknown>[];
  dataModel: Record<string, unknown>;
};
const bindingPath = (value: unknown): string | undefined => {
  if (value === null || typeof value !== "object" || Array.isArray(value)) return undefined;
  const path = (value as Record<string, unknown>)["@path"];
  return typeof path === "string" ? path : undefined;
};

const variantHarness: Record<string, Record<string, Partial<HarnessRecipe>>> = ${serialize(variantHarness)};
const harnessForArgs = (
  args: Record<string, unknown>,
  storyHarness: Partial<HarnessRecipe> = {}
): HarnessRecipe => {
  let harness: HarnessRecipe = { componentId: ${JSON.stringify(fixture.componentId ?? "root")}, properties: baseProperties, supportingComponents, dataModel };
  for (const [property, recipes] of Object.entries(variantHarness)) {
    const recipe = recipes[String(args[property])];
    if (recipe) harness = { ...harness, ...recipe };
  }
  harness = { ...harness, ...storyHarness };
  const model = new DataModel(harness.dataModel);
  const properties = { ...harness.properties, ...args };
  for (const [property, value] of Object.entries(harness.properties)) {
    const path = bindingPath(value);
    if (path === undefined) continue;
    properties[property] = value;
    if (Object.hasOwn(args, property)) model.set(path, args[property]);
  }
  const controlledDataModel = model.get<Record<string, unknown>>("/");
  model.dispose();
  return { ...harness, properties, dataModel: controlledDataModel };
};

const renderSurface = (args: Record<string, unknown>, storyHarness: Partial<HarnessRecipe> = {}) => ({
  Component: SurfaceHarness,
  props: {
    component: ${JSON.stringify(component.name)},
    onAction: emitAction,
    ...harnessForArgs(args, storyHarness),
  },
});

const meta: Meta<HarnessProps> = {
  title: ${JSON.stringify(`Basic/${component.name}`)},
  argTypes: ${serialize(argTypesFor(component), 1)},
  parameters: { controls: { expanded: true }, layout: ${JSON.stringify(fixture.layout ?? "centered")} },
  render: (args, { parameters }) => renderSurface(args, parameters["harness"]),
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

export function generateBasicStoryOrder(): string {
  const names = basicDefinition.components.map((component) => component.name);
  return `// Generated by generate:stories. Do not edit.\n// Storybook evaluates storySort without its module closure.\nexport const basicComponentOrder = ${JSON.stringify(names)};\nObject.assign(globalThis, { __a2uiBasicComponentOrder: basicComponentOrder });\n`;
}

export function generateBasicStories(
  storyFixtures: Readonly<Record<string, StoryFixture>> = basicStoryFixtures,
): GeneratedStory[] {
  return basicDefinition.components.map((component) => {
    const fixture = storyFixtures[component.name];
    if (!fixture) {
      throw new Error(
        `Missing Storybook fixture for Basic component ${component.name}`,
      );
    }
    return generateStory(component, fixture);
  });
}
