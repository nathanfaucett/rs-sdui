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
  "text-sm",
  "leading-6",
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
  "rounded-md",
  "rounded-xl",
  "border",
  "border-0",
  "bg-card",
  "bg-border",
  "bg-transparent",
  "p-6",
  "p-0",
  "text-card-foreground",
  "shadow-xs",
  "shadow-sm",
  "shadow-none",
  "h-9",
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

function selectorFor(utility) {
  const variants = utility.split(":").slice(0, -1);
  const suffix = variants.map((variant) => `:${variant}`).join("");
  return `.${window.CSS.escape(utility)}${suffix}`;
}

test("Basic packages the default shadcn neutral theme and UI SDK aliases", async () => {
  const source = await readFile(new URL("../src/styles.css", import.meta.url), "utf8");
  const requiredSnippets = [
    "@custom-variant dark",
    "--radius: 0.625rem",
    "--background: oklch(1 0 0)",
    "--primary: oklch(0.205 0 0)",
    "--primary-foreground: oklch(0.985 0 0)",
    "--background: oklch(0.145 0 0)",
    "--primary: oklch(0.922 0 0)",
    "--border: oklch(1 0 0 / 10%)",
    "--ui-background: var(--background)",
    "--ui-primary: var(--primary)",
    "--ui-radius: var(--radius-md)",
    "--ui-font-size: var(--text-sm)",
    "--color-card: var(--card)",
    "--radius-card: var(--radius)",
  ];
  for (const snippet of requiredSnippets) assert.ok(source.includes(snippet), snippet);
});

test("every Basic utility is static and present in compiled package CSS", async () => {
  const sourceNames = [
    "layout.ts",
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
    "components/BasicButton.svelte",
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
    const selector = selectorFor(utility);
    const selectorForms = [`${selector}{`, `${selector},`, `,${selector}{`, `,${selector},`];
    assert.ok(
      selectorForms.some((form) => compiled.includes(form)),
      `${utility} is missing from styles.css`
    );
  }
});
