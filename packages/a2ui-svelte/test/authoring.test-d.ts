import type { Component, ComponentProps } from "svelte";
import { z } from "zod";
import {
  defineComponent,
  type ViewProps,
  type WireProps,
} from "@sdui/a2ui-core/authoring";

type Equal<Left, Right> =
  (<Type>() => Type extends Left ? 1 : 2) extends <Type>() => Type extends Right
    ? 1
    : 2
    ? true
    : false;
type Assert<Value extends true> = Value;
type Simplify<Value> = { [Key in keyof Value]: Value[Key] } & {};

const textSchema = z.object({
  text: z.string(),
  count: z.number().optional(),
});
declare const textView: Component<{
  text: string;
  count?: number | undefined;
}>;

const Text = defineComponent({
  name: "Text",
  schema: textSchema,
  view: textView,
});

export type SchemaIsExact = Assert<
  Equal<typeof Text.schema, typeof textSchema>
>;
export type ViewIsExact = Assert<
  Equal<
    Simplify<ComponentProps<typeof Text.view>>,
    Simplify<ViewProps<typeof Text>>
  >
>;
export type WireIsExact = Assert<
  Equal<WireProps<typeof Text>, z.input<typeof textSchema>>
>;

const validWire: WireProps<typeof Text> = { text: "Ready", count: 1 };
const validView: ViewProps<typeof Text> = { text: "Ready", count: 1 };
// @ts-expect-error The wire text must be a string.
const invalidWire: WireProps<typeof Text> = { text: 1 };
// @ts-expect-error Required text cannot be omitted from view props.
const invalidView: ViewProps<typeof Text> = { count: 1 };

void [validWire, validView, invalidWire, invalidView];
