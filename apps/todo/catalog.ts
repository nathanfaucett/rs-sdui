import { DynamicString, defineCatalog, defineFunction } from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";

export const todoCatalog = defineCatalog({
  catalogId: "todo:commands",
  title: "Todo application commands",
  components: [],
  functions: [
    defineFunction({
      name: "addTodo",
      description: "Adds one Todo with a non-empty title.",
      schema: z.object({ title: DynamicString }),
      returnType: "void",
      allowedCallers: "rendererOrAgent",
      execute: () => {
        throw new Error("addTodo executes in the Rust application");
      },
    }),
  ],
});
