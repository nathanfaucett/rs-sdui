import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const requiredUtilities = [
  "flex",
  "flex-row",
  "flex-col",
  "flex-wrap",
  "inline",
  "inline-flex",
  "block",
  "contents",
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
  "underline",
  "text-inherit",
  "text-muted-foreground",
  "text-(--ui-primary)",
  "text-(--ui-destructive)",
  "size-6",
  "size-10",
  "fill-current",
  "rounded-full",
  "rounded-(--ui-radius)",
  "max-w-24",
  "max-w-full",
  "max-h-96",
  "min-h-20",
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
  "border-0",
  "bg-card",
  "bg-border",
  "bg-transparent",
  "p-4",
  "p-0",
  "text-card-foreground",
  "shadow-sm",
  "shadow-none",
  "h-full",
  "self-stretch",
  "h-px",
  "w-px",
  "absolute",
  "right-4",
  "top-4",
  "sr-only",
  "hover:bg-transparent",
];

const selectors = {
  "grow-(--a2ui-weight)": ".grow-\\(--a2ui-weight\\){",
  "rounded-(--ui-radius)": ".rounded-\\(\\-\\-ui-radius\\){",
  "text-(--ui-primary)": ".text-\\(\\-\\-ui-primary\\){",
  "text-(--ui-destructive)": ".text-\\(\\-\\-ui-destructive\\){",
  "hover:bg-transparent": ".hover\\:bg-transparent:hover{",
};

test("every Basic utility is static and present in compiled package CSS", async () => {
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
    "components/TabsView.svelte",
    "components/ModalView.svelte",
    "components/DividerView.svelte",
    "components/ButtonView.svelte",
    "components/TextFieldView.svelte",
    "components/CheckBoxView.svelte",
    "components/ChoicePickerView.svelte",
    "components/SliderView.svelte",
    "components/DateTimeInputView.svelte",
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
    const selector = selectors[utility] ?? `.${utility}{`;
    assert.ok(compiled.includes(selector), `${utility} is missing from styles.css`);
  }
});
