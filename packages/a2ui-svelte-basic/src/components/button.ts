import {
  Action,
  annotateSchema,
  Checkable,
  CheckRule,
  Child,
  type ComponentDefinition,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../schemas.js";
import ButtonView from "./ButtonView.svelte";

export const buttonSchema = annotateSchema(
  z.object({
    "@checks": z.array(CheckRule).optional(),
    child: Child.describe(
      "The ID of the child component. Use a 'Text' component for a labeled button. Only use an 'Icon' if the requirements explicitly ask for an icon-only button."
    ),
    variant: z
      .enum(["default", "primary", "borderless"])
      .default("default")
      .describe(
        "A hint for the button style. If omitted, a default button style is used. 'primary' indicates this is the main call-to-action button. 'borderless' means the button has no visual border or background, making its child content appear like a clickable link."
      ),
    action: Action,
    weight: Weight.optional(),
  }),
  { mixins: [Checkable] }
);

export const Button: ComponentDefinition<typeof buttonSchema, typeof ButtonView> =
  defineComponent({
    name: "Button",
    schema: buttonSchema,
    view: ButtonView,
  });
export { default as ButtonView } from "./ButtonView.svelte";
