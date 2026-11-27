import { annotateSchema, localDefinition } from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";

export const Weight = localDefinition(
  "Weight",
  annotateSchema(z.number(), {
    keywords: {
      description:
        "The relative weight of this component within a Row or Column. This is similar to the CSS 'flex-grow' property. Note: this may ONLY be set when the component is a direct descendant of a Row or Column.",
    },
  })
);
