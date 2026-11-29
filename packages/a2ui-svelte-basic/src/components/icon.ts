import {
  type ComponentDefinition,
  DataBinding,
  DynamicString,
  defineComponent,
} from "@sdui/a2ui-svelte/authoring";
import { z } from "zod";
import { Weight } from "../weight.js";
import IconView from "./IconView.svelte";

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
    .xor([z.enum(iconNames), z.object({ svgPath: DynamicString }).strict(), DataBinding])
    .describe("The name of the icon to display."),
  weight: Weight.optional(),
});

export const Icon: ComponentDefinition<typeof iconSchema, typeof IconView> = defineComponent({
  name: "Icon",
  schema: iconSchema,
  view: IconView,
});
export { default as IconView } from "./IconView.svelte";
