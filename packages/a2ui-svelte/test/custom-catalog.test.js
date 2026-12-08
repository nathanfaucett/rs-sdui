import assert from "node:assert/strict";
import { unlink, writeFile } from "node:fs/promises";
import { test } from "node:test";
import {
  Catalog,
  isComponentNode,
  MessageProcessor,
  NodeResolver,
  peekValue,
} from "@a2ui/web_core";
import { compile } from "svelte/compiler";
import { render } from "svelte/server";
import { z } from "zod";
import {
  Action,
  Child,
  DynamicNumber,
  DynamicString,
  defineCatalog,
  defineComponent,
  defineFunction,
} from "@sdui/a2ui-core/authoring";
import { emitCatalogJson } from "@sdui/a2ui-core/catalog-json";
import { createRuntimeCatalog } from "@sdui/a2ui-core/runtime-catalog";
import { toViewProps } from "@sdui/a2ui-core/runtime-properties";

const metricCardSource = `<script>
  let { label, value, child, action } = $props();
</script>

<article>
  <h2>{label}</h2>
  <output>{value}</output>
  <span>{child.type}</span>
  <button type="button" onclick={action}>Record</button>
</article>`;

const DetailView = () => {
  throw new Error("The placeholder test renders MetricCard only");
};

test("custom catalog generates, loads, resolves, renders, writes, and dispatches", async () => {
  const compiled = compile(metricCardSource, {
    filename: "MetricCard.svelte",
    generate: "server",
  });
  const moduleUrl = new URL(
    "../dist/metric-card-test-view.mjs",
    import.meta.url,
  );
  await writeFile(moduleUrl, compiled.js.code, "utf8");

  let resolver;
  let processor;
  try {
    const { default: MetricCardView } = await import(moduleUrl.href);
    const MetricCard = defineComponent({
      name: "MetricCard",
      schema: z.object({
        label: DynamicString,
        value: DynamicNumber,
        child: Child,
        action: Action,
      }),
      view: MetricCardView,
    });
    const Detail = defineComponent({
      name: "Detail",
      schema: z.object({ text: DynamicString }),
      view: DetailView,
    });
    const double = defineFunction({
      name: "double",
      schema: z.object({ value: DynamicNumber }),
      returnType: "number",
      execute: ({ value }) => value * 2,
    });
    const definition = defineCatalog({
      catalogId: "https://example.com/catalogs/operations.json",
      title: "Operations",
      components: [MetricCard, Detail],
      functions: [double],
    });
    const document = emitCatalogJson(definition);
    assert.deepEqual(emitCatalogJson(definition), document);
    assert.deepEqual(Catalog.fromJson(document).toJson(), document);

    const runtime = createRuntimeCatalog(document, definition);
    assert.deepEqual(runtime.toJson(), document);
    const actions = [];
    processor = new MessageProcessor([runtime], (action) =>
      actions.push(action),
    );
    processor.processMessages({
      version: "1.0",
      createSurface: {
        surfaceId: "main",
        catalogId: definition.catalogId,
        components: [
          {
            id: "root",
            component: "MetricCard",
            label: { "@path": "/label" },
            value: {
              "@call": "double",
              args: { value: { "@path": "/value" } },
            },
            child: "detail",
            action: {
              event: {
                name: "record",
                context: { value: { "@path": "/value" } },
              },
            },
          },
          { id: "detail", component: "Detail", text: "Details" },
        ],
        dataModel: { label: "Revenue", value: 4 },
      },
    });

    const surface = processor.getSurface("main");
    assert.ok(surface);
    resolver = new NodeResolver(surface);
    const root = peekValue(resolver.rootNode);
    assert.ok(root);
    const props = toViewProps(peekValue(root.props));
    assert.equal(props.label, "Revenue");
    assert.equal(props.value, 8);
    assert.equal(typeof props.setLabel, "function");
    assert.equal(props.setValue, undefined);
    assert.ok(isComponentNode(props.child));
    assert.equal(props.child.type, "Detail");

    const rendered = await render(MetricCardView, { props });
    assert.match(rendered.body, /Revenue/);
    assert.match(rendered.body, /8/);
    assert.match(rendered.body, /Detail/);
    assert.match(rendered.body, /<button/);

    props.setLabel("Profit");
    assert.equal(surface.dataModel.get("/label"), "Profit");
    assert.equal(actions.length, 0);
    await props.action();
    assert.equal(actions.length, 1);
    assert.equal(actions[0].name, "record");
    assert.equal(actions[0].sourceComponentId, "root");
    assert.deepEqual(actions[0].context, { value: 4 });
    assert.deepEqual(runtime.toJson(), document);
  } finally {
    resolver?.dispose();
    processor?.dispose();
    await unlink(moduleUrl);
  }
});
