import type { ComponentNode, NodeAction } from "@a2ui/web_core";
import type { Component, ComponentProps } from "svelte";
import { z } from "zod";
import {
  Action,
  CheckRule,
  Child,
  ChildList,
  type DataBinding,
  DynamicBoolean,
  DynamicNumber,
  DynamicString,
  type DynamicValue,
  defineComponent,
  type FunctionCall,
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
type Compatible<Left, Right> = Left extends Right
  ? Right extends Left
    ? true
    : false
  : false;
type IsAny<Value> = 0 extends 1 & Value ? true : false;
type HasAny<Value> =
  IsAny<Value> extends true
    ? true
    : Value extends ComponentNode
      ? false
      : Value extends (...args: never[]) => unknown
        ? false
        : Value extends readonly (infer Item)[]
          ? HasAny<Item>
          : Value extends object
            ? true extends {
                [Key in keyof Value]: HasAny<Value[Key]>;
              }[keyof Value]
              ? true
              : false
            : false;

const formSchema = z.object({
  label: DynamicString,
  value: DynamicNumber,
  enabled: DynamicBoolean.optional(),
  child: Child,
  children: ChildList,
  action: Action,
  checks: z.array(CheckRule).optional(),
  nested: z.object({ child: Child, values: z.array(DynamicString) }),
});
declare const formView: Component<{
  label: string;
  value: number;
  enabled?: boolean | undefined;
  child: ComponentNode;
  children: ComponentNode[];
  action: NodeAction;
  checks?: z.output<typeof CheckRule>[] | undefined;
  nested: { child: ComponentNode; values: string[] };
  setLabel?: (value: string) => void;
  setValue?: (value: number) => void;
  setEnabled?: (value: boolean) => void;
}>;
const Form = defineComponent({
  name: "Form",
  schema: formSchema,
  view: formView,
});

export type ComponentPropsMatch = Assert<
  Compatible<ComponentProps<typeof Form.view>, ViewProps<typeof Form>>
>;
export type WireHasNoAny = Assert<Equal<HasAny<WireProps<typeof Form>>, false>>;
export type ViewHasNoAny = Assert<Equal<HasAny<ViewProps<typeof Form>>, false>>;
export type DynamicValueHasNoAny = Assert<
  Equal<HasAny<z.input<typeof DynamicValue>>, false>
>;
export type NestedArgsHaveNoAny = Assert<
  Equal<HasAny<NonNullable<z.input<typeof FunctionCall>["args"]>>, false>
>;

const atPath: z.input<typeof DataBinding> = { "@path": "/form/value" };
const plainPath: z.input<typeof DataBinding> = { path: "/form/value" };
const atCall: z.input<typeof FunctionCall> = {
  "@call": "formatNumber",
  catalogId: "https://example.com/catalog.json",
  args: { value: { "@path": "/form/value" }, nested: [1, { deep: true }] },
};
const plainCall: z.input<typeof FunctionCall> = { call: "required" };
const validWire: WireProps<typeof Form> = {
  label: { "@path": "/form/label" },
  value: { call: "numberValue" },
  enabled: true,
  child: "child-id",
  children: { componentId: "item", path: "/items" },
  action: {
    event: { name: "save", context: { value: { "@path": "/form/value" } } },
  },
  checks: [{ condition: { "@call": "required" }, message: "Required" }],
  nested: { child: "nested-child", values: ["one", { path: "/two" }] },
};

// @ts-expect-error A binding requires @path or path.
const invalidBinding: z.input<typeof DataBinding> = {};
// @ts-expect-error A call requires @call or call.
const invalidCall: z.input<typeof FunctionCall> = { args: {} };
// @ts-expect-error A string property does not accept a number literal.
const invalidLabel: WireProps<typeof Form> = { ...validWire, label: 4 };
// @ts-expect-error A child ID is a string.
const invalidChild: WireProps<typeof Form> = { ...validWire, child: 4 };
// @ts-expect-error Static child IDs are strings.
const invalidChildren: WireProps<typeof Form> = { ...validWire, children: [4] };
// @ts-expect-error An action requires an event or functionCall.
const invalidAction: WireProps<typeof Form> = { ...validWire, action: {} };

void [
  atPath,
  plainPath,
  atCall,
  plainCall,
  validWire,
  invalidBinding,
  invalidCall,
  invalidLabel,
  invalidChild,
  invalidChildren,
  invalidAction,
];
