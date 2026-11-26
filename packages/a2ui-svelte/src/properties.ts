import type { ComponentNode, NodeAction } from "@a2ui/web_core";
import type { z } from "zod";

type IsAny<Value> = 0 extends 1 & Value ? true : false;
type DynamicBranch = z.$brand<"DataBinding"> | z.$brand<"FunctionCall">;
type HasDynamic<Value> = [Extract<NonNullable<Value>, DynamicBranch>] extends [never]
  ? false
  : true;

export type ResolveViewValue<Value> =
  IsAny<Value> extends true
    ? unknown
    : Value extends z.$brand<"Action">
      ? NodeAction
      : Value extends z.$brand<"Child">
        ? ComponentNode
        : Value extends z.$brand<"ChildList">
          ? ComponentNode[]
          : Value extends z.$brand<"CheckRule">
            ? Value
            : Value extends DynamicBranch
              ? never
              : Value extends readonly (infer Item)[]
                ? ResolveViewValue<Item>[]
                : Value extends object
                  ? ResolveViewProperties<Value>
                  : Value;

type SetterProperties<Value> = {
  [Key in keyof Value as HasDynamic<Value[Key]> extends true
    ? `set${Capitalize<string & Key>}`
    : never]?: (value: NonNullable<ResolveViewValue<Value[Key]>>) => void;
};

export type ResolveViewProperties<Value> = Value extends object
  ? {
      [Key in keyof Value]: ResolveViewValue<Value[Key]>;
    } & SetterProperties<Value>
  : never;

export type ResolveDynamicValue<Value> =
  IsAny<Value> extends true
    ? unknown
    : Value extends DynamicBranch
      ? never
      : Value extends readonly (infer Item)[]
        ? ResolveDynamicValue<Item>[]
        : Value extends object
          ? { [Key in keyof Value]: ResolveDynamicValue<Value[Key]> }
          : Value;
