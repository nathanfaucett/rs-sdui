import assert from "node:assert/strict";
import { test } from "node:test";
import {
  ComponentModel,
  MessageProcessor,
  NodeResolver,
  peekValue,
  SurfaceModel,
} from "@a2ui/web_core";
import { flushSync, mount, unmount } from "svelte";
import { z } from "zod";
import {
  Action,
  annotateSchema,
  Checkable,
  Child,
  ChildList,
  DynamicString,
  DynamicValue,
  defineCatalog,
  defineComponent,
  defineFunction,
} from "@sdui/a2ui-core/authoring";
import { emitCatalogJson } from "@sdui/a2ui-core/catalog-json";
import { A2uiNode, A2uiSurface } from "@sdui/a2ui-svelte";
import { createRuntimeCatalog } from "@sdui/a2ui-core/runtime-catalog";
import { document, target } from "./dom.js";
import ActionView from "./fixtures/ActionView.svelte";
import AlternateLabelView from "./fixtures/AlternateLabelView.svelte";
import InputView from "./fixtures/InputView.svelte";
import LabelView from "./fixtures/LabelView.svelte";
import StackView, { mounts as stackMounts } from "./fixtures/StackView.svelte";
import StatefulLabelView, {
  mounts as statefulMounts,
} from "./fixtures/StatefulLabelView.svelte";
import SurfaceHarness from "./fixtures/SurfaceHarness.svelte";

test("renders inbound data updates through the public surface", async () => {
  const Label = defineComponent({
    name: "Label",
    schema: z.object({ text: DynamicString }),
    view: LabelView,
  });
  const definition = defineCatalog({
    catalogId: "https://example.com/catalogs/renderer.json",
    title: "Renderer test",
    components: [Label],
  });
  const runtime = createRuntimeCatalog(emitCatalogJson(definition), definition);
  const processor = new MessageProcessor([runtime]);
  const app = mount(A2uiSurface, {
    target: target(),
    props: { surface: undefined },
  });

  try {
    processor.processMessages({
      version: "1.0",
      createSurface: {
        surfaceId: "main",
        catalogId: definition.catalogId,
        components: [
          { id: "root", component: "Label", text: { "@path": "/text" } },
        ],
        dataModel: { text: "Before" },
      },
    });
    const surface = processor.getSurface("main");
    assert.ok(surface);
    const updatedApp = mount(A2uiSurface, {
      target: target(),
      props: { surface },
    });
    flushSync();
    assert.equal(document.body.textContent.trim(), "Before");

    processor.processMessages({
      version: "1.0",
      updateDataModel: { surfaceId: "main", path: "/text", value: "After" },
    });
    flushSync();
    assert.equal(document.body.textContent.trim(), "After");

    await unmount(updatedApp);
    await unmount(app);
  } finally {
    processor.dispose();
    document.body.replaceChildren();
  }
});

test("passes setters, validation results, and actions through resolved views", async () => {
  const Input = defineComponent({
    name: "Input",
    schema: annotateSchema(z.object({ value: DynamicString }), {
      mixins: [Checkable],
    }),
    view: InputView,
  });
  const Button = defineComponent({
    name: "Button",
    schema: z.object({ action: Action, label: DynamicString }),
    view: ActionView,
  });
  const Stack = defineComponent({
    name: "Stack",
    schema: z.object({ children: ChildList }),
    view: StackView,
  });
  const required = defineFunction({
    name: "required",
    schema: z.object({ value: DynamicValue }),
    returnType: "boolean",
    execute: ({ value }) => Boolean(value),
  });
  const definition = defineCatalog({
    catalogId: "https://example.com/catalogs/inputs.json",
    title: "Input test",
    components: [Input, Button, Stack],
    functions: [required],
  });
  const documentJson = emitCatalogJson(definition);
  const runtime = createRuntimeCatalog(documentJson, definition);
  const actions = [];
  const processor = new MessageProcessor([runtime], (action) =>
    actions.push(action),
  );
  processor.processMessages({
    version: "1.0",
    createSurface: {
      surfaceId: "main",
      catalogId: definition.catalogId,
      components: [
        { id: "root", component: "Stack", children: ["field", "save"] },
        {
          id: "field",
          component: "Input",
          value: { "@path": "/name" },
          "@checks": [
            {
              condition: {
                "@call": "required",
                args: { value: { "@path": "/name" } },
              },
              message: "Required",
            },
          ],
        },
        {
          id: "save",
          component: "Button",
          label: "Save",
          action: {
            event: { name: "record", context: { value: { "@path": "/name" } } },
          },
        },
      ],
      dataModel: { name: "" },
    },
  });
  const surface = processor.getSurface("main");
  assert.ok(surface);
  const app = mount(A2uiSurface, { target: target(), props: { surface } });
  flushSync();

  try {
    const input = document.querySelector('input[aria-label="Name"]');
    assert.ok(input);
    assert.equal(input.value, "");
    assert.equal(document.querySelector("[data-valid]").textContent, "false");
    assert.equal(
      document.querySelector("[data-result-count]").textContent,
      "1",
    );
    assert.equal(
      document.querySelector("[data-errors]").textContent.trim(),
      "Required",
    );

    input.value = "Ada";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    flushSync();
    assert.equal(surface.dataModel.get("/name"), "Ada");
    assert.equal(input.value, "Ada");
    assert.equal(document.querySelector("[data-valid]").textContent, "true");
    assert.equal(
      document.querySelector("[data-result-count]").textContent,
      "0",
    );
    assert.equal(
      document.querySelector("[data-errors]").textContent.trim(),
      "",
    );
    assert.equal(actions.length, 0);

    document.querySelector("[data-action]").click();
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.equal(actions.length, 1);
    assert.equal(actions[0].name, "record");
    assert.equal(actions[0].sourceComponentId, "save");
    assert.deepEqual(actions[0].context, { value: "Ada" });
    assert.deepEqual(runtime.toJson(), documentJson);
  } finally {
    await unmount(app);
    processor.dispose();
    document.body.replaceChildren();
  }
});

test("keeps single, template, and nested children live with relative setters", async () => {
  const Input = defineComponent({
    name: "Input",
    schema: z.object({ value: DynamicString }),
    view: InputView,
  });
  const Label = defineComponent({
    name: "Label",
    schema: z.object({ text: DynamicString }),
    view: LabelView,
  });
  const Stack = defineComponent({
    name: "Stack",
    schema: z.object({
      child: Child.optional(),
      children: ChildList,
      sections: z.array(z.object({ title: DynamicString, child: Child })),
    }),
    view: StackView,
  });
  const definition = defineCatalog({
    catalogId: "https://example.com/catalogs/children.json",
    title: "Children test",
    components: [Input, Label, Stack],
  });
  const runtime = createRuntimeCatalog(emitCatalogJson(definition), definition);
  const processor = new MessageProcessor([runtime]);
  processor.processMessages({
    version: "1.0",
    createSurface: {
      surfaceId: "main",
      catalogId: definition.catalogId,
      components: [
        {
          id: "root",
          component: "Stack",
          child: "single",
          children: { componentId: "row", path: "/items" },
          sections: [{ title: "Nested", child: "nested_leaf" }],
        },
        { id: "single", component: "Label", text: "Single" },
        { id: "row", component: "Input", value: { "@path": "label" } },
        { id: "nested_leaf", component: "Label", text: "Nested leaf" },
      ],
      dataModel: { items: [{ label: "A" }, { label: "B" }] },
    },
  });
  const surface = processor.getSurface("main");
  assert.ok(surface);
  const app = mount(A2uiSurface, { target: target(), props: { surface } });
  flushSync();

  try {
    const labels = () =>
      [...document.querySelectorAll("[data-label]")].map(
        (element) => element.textContent,
      );
    const inputs = () => [
      ...document.querySelectorAll('input[aria-label="Name"]'),
    ];
    assert.deepEqual(labels(), ["Single", "Nested leaf"]);
    assert.deepEqual(
      inputs().map((input) => input.value),
      ["A", "B"],
    );
    assert.equal(
      document.querySelector("[data-stack] h3").textContent,
      "Nested",
    );

    const first = inputs()[0];
    first.value = "A2";
    first.dispatchEvent(new Event("input", { bubbles: true }));
    flushSync();
    assert.equal(surface.dataModel.get("/items/0/label"), "A2");
    assert.equal(first.value, "A2");

    processor.processMessages({
      version: "1.0",
      updateDataModel: {
        surfaceId: "main",
        path: "/items",
        value: [{ label: "Only" }],
      },
    });
    flushSync();
    assert.equal(inputs().length, 1);
    assert.equal(inputs()[0].value, "Only");
    assert.deepEqual(labels(), ["Single", "Nested leaf"]);

    processor.processMessages({
      version: "1.0",
      updateComponents: {
        surfaceId: "main",
        components: [
          { id: "single", component: "Label", text: "Single updated" },
        ],
      },
    });
    flushSync();
    assert.deepEqual(labels(), ["Single updated", "Nested leaf"]);
  } finally {
    await unmount(app);
    processor.dispose();
    document.body.replaceChildren();
  }
});

test("dispatches duplicate component names by implementation and skips non-ready nodes", async () => {
  const Stack = defineComponent({
    name: "Stack",
    schema: z.object({ children: ChildList }),
    view: StackView,
  });
  const firstDefinition = defineCatalog({
    catalogId: "https://example.com/catalogs/first.json",
    title: "First catalog",
    components: [
      Stack,
      defineComponent({
        name: "Label",
        schema: z.object({ text: DynamicString }),
        view: LabelView,
      }),
    ],
  });
  const secondDefinition = defineCatalog({
    catalogId: "https://example.com/catalogs/second.json",
    title: "Second catalog",
    components: [
      defineComponent({
        name: "Label",
        schema: z.object({ text: DynamicString }),
        view: AlternateLabelView,
      }),
    ],
  });
  const first = createRuntimeCatalog(
    emitCatalogJson(firstDefinition),
    firstDefinition,
  );
  const second = createRuntimeCatalog(
    emitCatalogJson(secondDefinition),
    secondDefinition,
  );
  const processor = new MessageProcessor([first, second]);
  processor.processMessages({
    version: "1.0",
    createSurface: {
      surfaceId: "main",
      catalogId: firstDefinition.catalogId,
      components: [
        {
          id: "root",
          component: "Stack",
          children: ["first", "second", "pending", "unknown"],
        },
        { id: "first", component: "Label", text: "First" },
        {
          id: "second",
          component: "Label",
          catalogId: secondDefinition.catalogId,
          text: "Second",
        },
        { id: "unknown", component: "NotRegistered", text: "Hidden" },
      ],
    },
  });
  const surface = processor.getSurface("main");
  assert.ok(surface);
  stackMounts.length = 0;
  const app = mount(A2uiSurface, { target: target(), props: { surface } });
  flushSync();

  try {
    const labels = () =>
      [...document.querySelectorAll("[data-label]")].map(
        (element) => element.textContent,
      );
    assert.deepEqual(labels(), ["First", "ALT:Second"]);
    assert.equal(stackMounts.length, 1);
    assert.doesNotMatch(document.body.textContent, /Hidden/);

    processor.processMessages({
      version: "1.0",
      updateComponents: {
        surfaceId: "main",
        components: [
          {
            id: "pending",
            component: "Label",
            catalogId: secondDefinition.catalogId,
            text: "Late",
          },
        ],
      },
    });
    flushSync();
    assert.deepEqual(labels(), ["First", "ALT:Second", "ALT:Late"]);
    assert.equal(stackMounts.length, 1);
  } finally {
    await unmount(app);
    processor.dispose();
    document.body.replaceChildren();
  }
});

test("handles cyclic and disposed nodes without taking resolver ownership", async () => {
  const Stack = defineComponent({
    name: "Stack",
    schema: z.object({ children: ChildList }),
    view: StackView,
  });
  const Label = defineComponent({
    name: "Label",
    schema: z.object({ text: DynamicString }),
    view: LabelView,
  });
  const definition = defineCatalog({
    catalogId: "https://example.com/catalogs/lifecycle.json",
    title: "Lifecycle test",
    components: [Stack, Label],
  });
  const runtime = createRuntimeCatalog(emitCatalogJson(definition), definition);
  const surface = new SurfaceModel("main", runtime);
  const resolver = new NodeResolver(surface);
  surface.componentsModel.addComponent(
    new ComponentModel(
      "root",
      "Stack",
      { children: ["pending", "unknown", "root"] },
      runtime,
    ),
  );
  surface.componentsModel.addComponent(
    new ComponentModel("unknown", "NotRegistered", { text: "Hidden" }, runtime),
  );
  const root = peekValue(resolver.rootNode);
  assert.ok(root);
  stackMounts.length = 0;
  const app = mount(A2uiNode, { target: target(), props: { node: root } });
  flushSync();

  try {
    assert.equal(stackMounts.length, 1);
    assert.equal(document.querySelectorAll("[data-label]").length, 0);

    surface.componentsModel.addComponent(
      new ComponentModel("pending", "Label", { text: "Resolved" }, runtime),
    );
    flushSync();
    assert.equal(document.querySelectorAll("[data-label]").length, 1);
    assert.equal(
      document.querySelector("[data-label]").textContent,
      "Resolved",
    );
    assert.equal(stackMounts.length, 1);
    assert.doesNotMatch(document.body.textContent, /Hidden/);

    await unmount(app);
    assert.equal(root.disposed, false);
    resolver.dispose();
    assert.equal(root.disposed, true);

    const disposedSurface = new SurfaceModel("disposed", runtime);
    const disposedResolver = new NodeResolver(disposedSurface);
    disposedSurface.componentsModel.addComponent(
      new ComponentModel("root", "Label", { text: "Remove me" }, runtime),
    );
    const disposedRoot = peekValue(disposedResolver.rootNode);
    assert.ok(disposedRoot);
    const disposedApp = mount(A2uiNode, {
      target: target(),
      props: { node: disposedRoot },
    });
    flushSync();
    assert.equal(
      document.querySelector("[data-label]").textContent,
      "Remove me",
    );

    disposedResolver.dispose();
    flushSync();
    assert.equal(disposedRoot.disposed, true);
    assert.equal(document.querySelector("[data-label]"), null);
    await unmount(disposedApp);
    disposedSurface.dispose();
  } finally {
    if (!resolver.disposed) resolver.dispose();
    surface.dispose();
    document.body.replaceChildren();
  }
});

test("keys view state by node identity across root replacement", async () => {
  const Label = defineComponent({
    name: "Label",
    schema: z.object({ text: DynamicString }),
    view: StatefulLabelView,
  });
  const definition = defineCatalog({
    catalogId: "https://example.com/catalogs/identity.json",
    title: "Identity test",
    components: [Label],
  });
  const runtime = createRuntimeCatalog(emitCatalogJson(definition), definition);
  const surface = new SurfaceModel("main", runtime);
  surface.componentsModel.addComponent(
    new ComponentModel("root", "Label", { text: "Initial" }, runtime),
  );
  statefulMounts.length = 0;
  const app = mount(A2uiSurface, { target: target(), props: { surface } });
  flushSync();

  try {
    let button = document.querySelector("[data-state]");
    assert.match(button.textContent, /^1:0:Initial$/);
    button.click();
    flushSync();
    assert.match(button.textContent, /^1:1:Initial$/);

    const model = surface.componentsModel.get("root");
    assert.ok(model);
    model.properties = { text: "Updated" };
    flushSync();
    assert.match(button.textContent, /^1:1:Updated$/);
    assert.equal(statefulMounts.length, 1);

    surface.componentsModel.removeComponent("root");
    surface.componentsModel.addComponent(
      new ComponentModel("root", "Label", { text: "Readded" }, runtime),
    );
    await new Promise((resolve) => setTimeout(resolve, 0));
    flushSync();
    button = document.querySelector("[data-state]");
    assert.match(button.textContent, /^2:0:Readded$/);
    assert.equal(statefulMounts.length, 2);
  } finally {
    await unmount(app);
    surface.dispose();
    document.body.replaceChildren();
  }
});

test("disposes replaced surface subscriptions and supports fresh-processor reconnection", async () => {
  const evaluations = [];
  const Label = defineComponent({
    name: "Label",
    schema: z.object({ text: DynamicString }),
    view: LabelView,
  });
  const format = defineFunction({
    name: "format",
    schema: z.object({ value: DynamicString }),
    returnType: "string",
    execute: ({ value }) => {
      evaluations.push(value);
      return `format:${value}`;
    },
  });
  const definition = defineCatalog({
    catalogId: "https://example.com/catalogs/reconnection.json",
    title: "Reconnection test",
    components: [Label],
    functions: [format],
  });
  const runtime = createRuntimeCatalog(emitCatalogJson(definition), definition);
  const processors = [];
  const connect = (text) => {
    const processor = new MessageProcessor([runtime]);
    processors.push(processor);
    processor.processMessages({
      version: "1.0",
      createSurface: {
        surfaceId: "main",
        catalogId: definition.catalogId,
        components: [
          {
            id: "root",
            component: "Label",
            text: { "@call": "format", args: { value: { "@path": "/text" } } },
          },
        ],
        dataModel: { text },
      },
    });
    const surface = processor.getSurface("main");
    assert.ok(surface);
    return { processor, surface };
  };

  const first = connect("First");
  const second = connect("Second");
  const app = mount(SurfaceHarness, { target: target() });
  app.setSurface(first.surface);
  flushSync();

  try {
    assert.equal(document.body.textContent.trim(), "format:First");
    app.setSurface(second.surface);
    flushSync();
    assert.equal(document.body.textContent.trim(), "format:Second");
    const afterReplacement = evaluations.length;

    first.processor.processMessages({
      version: "1.0",
      updateDataModel: { surfaceId: "main", path: "/text", value: "Stale" },
    });
    flushSync();
    assert.equal(evaluations.length, afterReplacement);
    assert.equal(document.body.textContent.trim(), "format:Second");

    second.processor.processMessages({
      version: "1.0",
      updateDataModel: { surfaceId: "main", path: "/text", value: "Updated" },
    });
    flushSync();
    assert.equal(document.body.textContent.trim(), "format:Updated");
    assert.ok(evaluations.length > afterReplacement);

    app.setSurface(undefined);
    flushSync();
    assert.equal(document.body.textContent.trim(), "");
    const afterClear = evaluations.length;
    second.processor.processMessages({
      version: "1.0",
      updateDataModel: { surfaceId: "main", path: "/text", value: "Ignored" },
    });
    flushSync();
    assert.equal(evaluations.length, afterClear);

    const reconnected = connect("Reconnected");
    app.setSurface(reconnected.surface);
    flushSync();
    assert.equal(document.body.textContent.trim(), "format:Reconnected");
    assert.ok(evaluations.length > afterClear);
    const beforeUnmount = evaluations.length;

    await unmount(app);
    reconnected.processor.processMessages({
      version: "1.0",
      updateDataModel: {
        surfaceId: "main",
        path: "/text",
        value: "After unmount",
      },
    });
    flushSync();
    assert.equal(evaluations.length, beforeUnmount);
    assert.equal(first.surface.disposed, false);
    assert.equal(second.surface.disposed, false);
    assert.equal(reconnected.surface.disposed, false);
  } finally {
    for (const processor of new Set(processors)) processor.dispose();
    document.body.replaceChildren();
  }
});
