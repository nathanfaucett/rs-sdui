import { z } from "zod";
import { externalReference } from "./annotations.js";

export const DataBinding = externalReference(
  z
    .union([
      z.object({ "@path": z.string() }).strict(),
      z.object({ path: z.string() }).strict(),
    ])
    .brand("DataBinding"),
  "DataBinding",
);

export const FunctionCall = externalReference(
  z
    .union([
      z
        .object({
          "@call": z.string(),
          catalogId: z.string().optional(),
          args: z.record(z.string(), z.unknown()).optional(),
        })
        .strict(),
      z
        .object({
          call: z.string(),
          catalogId: z.string().optional(),
          args: z.record(z.string(), z.unknown()).optional(),
        })
        .strict(),
    ])
    .brand("FunctionCall"),
  "FunctionCall",
);

export const DynamicString = externalReference(
  z.union([z.string(), DataBinding, FunctionCall]),
  "DynamicString",
);
export const DynamicNumber = externalReference(
  z.union([z.number(), DataBinding, FunctionCall]),
  "DynamicNumber",
);
export const DynamicBoolean = externalReference(
  z.union([z.boolean(), DataBinding, FunctionCall]),
  "DynamicBoolean",
);
export const DynamicStringList = externalReference(
  z.union([z.array(z.string()), DataBinding, FunctionCall]),
  "DynamicStringList",
);
export const DynamicValue = externalReference(
  z.union([
    z.string(),
    z.number(),
    z.boolean(),
    z.array(z.unknown()),
    DataBinding,
    FunctionCall,
    z.record(z.string(), z.unknown()),
  ]),
  "DynamicValue",
);

export const Child = externalReference(z.string().brand("Child"), "Child");
export const ChildList = externalReference(
  z
    .union([
      z.array(Child),
      z.object({ componentId: z.string(), path: z.string() }).strict(),
    ])
    .brand("ChildList"),
  "ChildList",
);

export const Action = externalReference(
  z
    .union([
      z
        .object({
          event: z
            .object({
              name: z.string(),
              userMessage: DynamicString.optional(),
              context: z.record(z.string(), DynamicValue).optional(),
            })
            .strict(),
        })
        .strict(),
      z.object({ functionCall: FunctionCall }).strict(),
    ])
    .brand("Action"),
  "Action",
);

export const CheckRule = externalReference(
  z
    .object({
      condition: z.union([DataBinding, FunctionCall]),
      message: z.string().optional(),
    })
    .strict()
    .brand("CheckRule"),
  "CheckRule",
);

export const Checkable = externalReference(
  z.object({ "@checks": z.array(CheckRule).optional() }),
  "Checkable",
);

export type DataBinding = z.output<typeof DataBinding>;
export type FunctionCall = z.output<typeof FunctionCall>;
export type DynamicValue = z.output<typeof DynamicValue>;
export type Child = z.output<typeof Child>;
export type ChildList = z.output<typeof ChildList>;
export type Action = z.output<typeof Action>;
export type CheckRule = z.output<typeof CheckRule>;
