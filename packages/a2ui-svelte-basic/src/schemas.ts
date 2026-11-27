import {
  annotateSchema,
  Child,
  ChildList,
  DataBinding,
  DynamicString,
  localDefinition,
} from "@sdui/a2ui-svelte/authoring";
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

export const textSchema = z.object({
  text: DynamicString.describe(
    "The text content to display. While simple Markdown formatting is supported (i.e. without HTML, images, or links), utilizing dedicated UI components is generally preferred for a richer and more structured presentation."
  ),
  variant: z.enum(["caption", "body"]).default("body").describe("A hint for the base text style."),
  weight: Weight.optional(),
});

export const imageSchema = z.object({
  url: DynamicString.describe("The URL of the image to display."),
  description: DynamicString.describe("Accessibility text for the image.").optional(),
  fit: z
    .enum(["contain", "cover", "fill", "none", "scaleDown"])
    .default("fill")
    .describe(
      "Specifies how the image should be resized to fit its container. This corresponds to the CSS 'object-fit' property."
    ),
  variant: z
    .enum(["icon", "avatar", "smallFeature", "mediumFeature", "largeFeature", "header"])
    .default("mediumFeature")
    .describe("A hint for the image size and style."),
  weight: Weight.optional(),
});

export const videoSchema = z.object({
  url: DynamicString.describe("The URL of the video to display."),
  posterUrl: DynamicString.describe(
    "The URL of the poster image to display before the video plays."
  ).optional(),
  weight: Weight.optional(),
});

export const audioPlayerSchema = z.object({
  url: DynamicString.describe("The URL of the audio to be played."),
  description: DynamicString.describe(
    "A description of the audio, such as a title or summary."
  ).optional(),
  weight: Weight.optional(),
});

export const iconNames = [
  "accountCircle",
  "add",
  "arrowBack",
  "arrowForward",
  "attachFile",
  "calendarToday",
  "call",
  "camera",
  "check",
  "close",
  "delete",
  "download",
  "edit",
  "event",
  "error",
  "fastForward",
  "favorite",
  "favoriteOff",
  "folder",
  "help",
  "home",
  "info",
  "locationOn",
  "lock",
  "lockOpen",
  "mail",
  "menu",
  "moreVert",
  "moreHoriz",
  "notificationsOff",
  "notifications",
  "pause",
  "payment",
  "person",
  "phone",
  "photo",
  "play",
  "print",
  "refresh",
  "rewind",
  "search",
  "send",
  "settings",
  "share",
  "shoppingCart",
  "skipNext",
  "skipPrevious",
  "star",
  "starHalf",
  "starOff",
  "stop",
  "upload",
  "visibility",
  "visibilityOff",
  "volumeDown",
  "volumeMute",
  "volumeOff",
  "volumeUp",
  "warning",
] as const;

export const iconSchema = z.object({
  name: z
    .xor([
      z.enum(iconNames),
      z.object({ svgPath: DynamicString }).strict(),
      DataBinding,
    ])
    .describe("The name of the icon to display."),
  weight: Weight.optional(),
});

export const rowSchema = z
  .object({
    children: ChildList.describe(
      "Defines the children. Use an array of strings for a fixed set of children, or a template object to generate children from a data list. Children cannot be defined inline, they must be referred to by ID."
    ),
    justify: z
      .enum(["center", "end", "spaceAround", "spaceBetween", "spaceEvenly", "start", "stretch"])
      .default("start")
      .describe(
        "Defines the arrangement of children along the main axis (horizontally). Use 'spaceBetween' to push items to the edges, or 'start'/'end'/'center' to pack them together."
      ),
    align: z
      .enum(["start", "center", "end", "stretch"])
      .default("stretch")
      .describe(
        "Defines the alignment of children along the cross axis (vertically). This is similar to the CSS 'align-items' property, but uses camelCase values (e.g., 'start')."
      ),
    weight: Weight.optional(),
  })
  .describe(
    "A layout component that arranges its children horizontally. To create a grid layout, nest Columns within this Row."
  );

export const columnSchema = z
  .object({
    children: ChildList.describe(
      "Defines the children. Use an array of strings for a fixed set of children, or a template object to generate children from a data list. Children cannot be defined inline, they must be referred to by ID."
    ),
    justify: z
      .enum(["start", "center", "end", "spaceBetween", "spaceAround", "spaceEvenly", "stretch"])
      .default("start")
      .describe(
        "Defines the arrangement of children along the main axis (vertically). Use 'spaceBetween' to push items to the edges (e.g. header at top, footer at bottom), or 'start'/'end'/'center' to pack them together."
      ),
    align: z
      .enum(["center", "end", "start", "stretch"])
      .default("stretch")
      .describe(
        "Defines the alignment of children along the cross axis (horizontally). This is similar to the CSS 'align-items' property."
      ),
    weight: Weight.optional(),
  })
  .describe(
    "A layout component that arranges its children vertically. To create a grid layout, nest Rows within this Column."
  );

export const listSchema = z.object({
  children: ChildList.describe(
    "Defines the children. Use an array of strings for a fixed set of children, or a template object to generate children from a data list."
  ),
  direction: z
    .enum(["vertical", "horizontal"])
    .default("vertical")
    .describe("The direction in which the list items are laid out."),
  align: z
    .enum(["start", "center", "end", "stretch"])
    .default("stretch")
    .describe("Defines the alignment of children along the cross axis."),
  weight: Weight.optional(),
});

export const cardSchema = z.object({
  child: Child.describe(
    "The ID of the single child component to be rendered inside the card. To display multiple elements, you MUST wrap them in a layout component (like Column or Row) and pass that container's ID here. Do NOT pass multiple IDs or a non-existent ID."
  ),
  weight: Weight.optional(),
});

export const dividerSchema = z.object({
  axis: z
    .enum(["horizontal", "vertical"])
    .default("horizontal")
    .describe("The orientation of the divider."),
  weight: Weight.optional(),
});
