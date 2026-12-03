import {
  DynamicNumber,
  DynamicString,
  defineCatalog,
  defineFunction,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";

export const todoCatalog = defineCatalog({
  catalogId: "todo:commands",
  title: "Todo application commands",
  components: [],
  functions: [
    defineFunction({
      name: "addTodo",
      description: "Adds one Todo with a non-empty title.",
      schema: z.object({ title: DynamicString }).strict(),
      returnType: "void",
      allowedCallers: "rendererOrAgent",
      execute: () => {
        throw new Error("addTodo executes in the Rust application");
      },
    }),
    defineFunction({
      name: "renameTodo",
      description: "Renames one Todo with a non-empty title.",
      schema: z.object({ id: DynamicNumber, title: DynamicString }).strict(),
      returnType: "void",
      allowedCallers: "rendererOrAgent",
      execute: () => {
        throw new Error("renameTodo executes in the Rust application");
      },
    }),
    defineFunction({
      name: "toggleTodo",
      description: "Completes or reopens one Todo.",
      schema: z.object({ id: DynamicNumber }).strict(),
      returnType: "void",
      allowedCallers: "rendererOrAgent",
      execute: () => {
        throw new Error("toggleTodo executes in the Rust application");
      },
    }),
    defineFunction({
      name: "deleteTodo",
      description: "Deletes one Todo.",
      schema: z.object({ id: DynamicNumber }).strict(),
      returnType: "void",
      allowedCallers: "rendererOrAgent",
      execute: () => {
        throw new Error("deleteTodo executes in the Rust application");
      },
    }),
    defineFunction({
      name: "setFilter",
      description: "Selects the visible Todo filter.",
      schema: z.object({ filter: z.enum(["all", "active", "completed"]) }).strict(),
      returnType: "void",
      allowedCallers: "rendererOrAgent",
      execute: () => {
        throw new Error("setFilter executes in the Rust application");
      },
    }),
    defineFunction({
      name: "clearCompleted",
      description: "Deletes every completed Todo.",
      schema: z.object({}).strict(),
      returnType: "void",
      allowedCallers: "rendererOrAgent",
      execute: () => {
        throw new Error("clearCompleted executes in the Rust application");
      },
    }),
  ],
});
