import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const requiredUtilities = [
  "flex",
  "flex-row",
  "flex-col",
  "inline",
  "inline-flex",
  "block",
  "gap-1",
  "gap-2",
  "gap-4",
  "justify-start",
  "justify-center",
  "justify-end",
  "justify-between",
  "justify-around",
  "justify-evenly",
  "justify-stretch",
  "items-start",
  "items-center",
  "items-end",
  "items-stretch",
  "min-w-0",
  "shrink",
  "basis-0",
  "grow-(--a2ui-weight)",
  "text-base",
  "text-xs",
  "text-sm",
  "leading-6",
  "italic",
  "text-inherit",
  "text-muted-foreground",
  "size-6",
  "size-10",
  "fill-current",
  "rounded-full",
  "max-w-24",
  "max-w-full",
  "max-h-96",
  "h-48",
  "h-auto",
  "w-full",
  "object-contain",
  "object-cover",
  "object-fill",
  "object-none",
  "object-scale-down",
  "overflow-y-auto",
  "overflow-x-auto",
  "rounded-card",
  "border",
  "bg-card",
  "p-4",
  "text-card-foreground",
  "shadow-sm",
  "h-full",
  "self-stretch",
  "h-px",
  "w-px",
  "bg-border",
];

test("every display and layout utility is static and present in compiled package CSS", async () => {
  const sourceNames = [
    "view-shared.ts",
    "components/TextView.svelte",
    "components/ImageView.svelte",
    "components/IconView.svelte",
    "components/VideoView.svelte",
    "components/AudioPlayerView.svelte",
    "components/RowView.svelte",
    "components/ColumnView.svelte",
    "components/ListView.svelte",
    "components/CardView.svelte",
    "components/DividerView.svelte",
  ];
  const sources = await Promise.all(
    sourceNames.map((name) => readFile(new URL(`../src/${name}`, import.meta.url), "utf8"))
  );
  const compiled = await readFile(new URL("../styles.css", import.meta.url), "utf8");
  for (const utility of requiredUtilities) {
    assert.ok(
      sources.some((source) => source.includes(utility)),
      `${utility} is not static`
    );
    const selector =
      utility === "grow-(--a2ui-weight)" ? ".grow-\\(--a2ui-weight\\){" : `.${utility}{`;
    assert.ok(compiled.includes(selector), `${utility} is missing from styles.css`);
  }
});
