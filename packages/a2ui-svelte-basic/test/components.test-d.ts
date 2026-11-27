import type { ComponentNode } from "@a2ui/web_core";
import type { Component, ComponentProps } from "svelte";
import type { z } from "zod";
import type { ViewProps, WireProps } from "@sdui/a2ui-svelte/authoring";
import {
  AudioPlayer,
  AudioPlayerView,
  Card,
  CardView,
  Column,
  ColumnView,
  Divider,
  DividerView,
  Icon,
  IconView,
  Image,
  ImageView,
  List,
  ListView,
  Row,
  RowView,
  Text,
  TextView,
  Video,
  VideoView,
} from "../dist/authoring.js";
import type { SharedViewProps } from "../dist/view-shared.js";

type Equal<Left, Right> =
  (<Type>() => Type extends Left ? 1 : 2) extends <Type>() => Type extends Right ? 1 : 2
    ? true
    : false;
type Assert<Value extends true> = Value;
type Simplify<Value> = { [Key in keyof Value]: Value[Key] } & {};
type IsAny<Value> = 0 extends 1 & Value ? true : false;
type ContainsAny<Value> =
  IsAny<Value> extends true
    ? true
    : Value extends readonly (infer Item)[]
      ? ContainsAny<Item>
      : Value extends object
        ? true extends { [Key in keyof Value]: ContainsAny<Value[Key]> }[keyof Value]
          ? true
          : false
        : false;
type WithoutAny<Value> = Assert<Equal<ContainsAny<Value>, false>>;
type ViewContract<
  Definition extends { readonly schema: z.ZodType },
  View extends Component,
> = Assert<
  Equal<Simplify<ComponentProps<View>>, Simplify<ViewProps<Definition> & SharedViewProps>>
>;

export type TextViewContract = ViewContract<typeof Text, typeof TextView>;
export type ImageViewContract = ViewContract<typeof Image, typeof ImageView>;
export type IconViewContract = ViewContract<typeof Icon, typeof IconView>;
export type VideoViewContract = ViewContract<typeof Video, typeof VideoView>;
export type AudioPlayerViewContract = ViewContract<typeof AudioPlayer, typeof AudioPlayerView>;
export type RowViewContract = ViewContract<typeof Row, typeof RowView>;
export type ColumnViewContract = ViewContract<typeof Column, typeof ColumnView>;
export type ListViewContract = ViewContract<typeof List, typeof ListView>;
export type CardViewContract = ViewContract<typeof Card, typeof CardView>;
export type DividerViewContract = ViewContract<typeof Divider, typeof DividerView>;

export type TextWireHasNoAny = WithoutAny<WireProps<typeof Text>>;
export type ImageWireHasNoAny = WithoutAny<WireProps<typeof Image>>;
export type IconWireHasNoAny = WithoutAny<WireProps<typeof Icon>>;
export type VideoWireHasNoAny = WithoutAny<WireProps<typeof Video>>;
export type AudioPlayerWireHasNoAny = WithoutAny<WireProps<typeof AudioPlayer>>;
export type RowWireHasNoAny = WithoutAny<WireProps<typeof Row>>;
export type ColumnWireHasNoAny = WithoutAny<WireProps<typeof Column>>;
export type ListWireHasNoAny = WithoutAny<WireProps<typeof List>>;
export type CardWireHasNoAny = WithoutAny<WireProps<typeof Card>>;
export type DividerWireHasNoAny = WithoutAny<WireProps<typeof Divider>>;
export type TextViewHasNoAny = WithoutAny<ViewProps<typeof Text>>;
export type ImageViewHasNoAny = WithoutAny<ViewProps<typeof Image>>;
export type IconViewHasNoAny = WithoutAny<ViewProps<typeof Icon>>;
export type VideoViewHasNoAny = WithoutAny<ViewProps<typeof Video>>;
export type AudioPlayerViewHasNoAny = WithoutAny<ViewProps<typeof AudioPlayer>>;
export type DividerViewHasNoAny = WithoutAny<ViewProps<typeof Divider>>;

declare const child: ComponentNode;

const validTextWire: WireProps<typeof Text> = { text: { "@path": "/text" } };
const validTextView: ViewProps<typeof Text> = {
  text: "Ready",
  variant: "body",
  setText: (value: string) => void value,
};
const validImageWire: WireProps<typeof Image> = { url: "/image.png" };
const validImageView: ViewProps<typeof Image> = {
  url: "/image.png",
  fit: "scaleDown",
  variant: "header",
  setUrl: (value: string) => void value,
};
const validIconView: ViewProps<typeof Icon> = {
  name: { svgPath: "M0 0" },
  setName: (value) => void value,
};
const validVideoView: ViewProps<typeof Video> = {
  url: "/video.mp4",
  posterUrl: "/poster.png",
};
const validAudioPlayerView: ViewProps<typeof AudioPlayer> = { url: "/audio.mp3" };
const validRowView: ViewProps<typeof Row> = {
  children: [child],
  justify: "spaceBetween",
  align: "center",
};
const validColumnView: ViewProps<typeof Column> = {
  children: [child],
  justify: "stretch",
  align: "stretch",
};
const validListView: ViewProps<typeof List> = {
  children: [child],
  direction: "horizontal",
  align: "end",
};
const validCardView: ViewProps<typeof Card> = { child };
const validDividerView: ViewProps<typeof Divider> = { axis: "vertical", weight: 0 };

// @ts-expect-error A data binding requires a path.
const invalidTextBinding: WireProps<typeof Text> = { text: {} };
// @ts-expect-error Image fit values use the canonical enum.
const invalidImageFit: WireProps<typeof Image> = { url: "/image.png", fit: "scale-down" };
// @ts-expect-error Resolved Text props include the default output variant.
const invalidTextView: ViewProps<typeof Text> = { text: "Ready" };
// @ts-expect-error Layout children are resolved component nodes.
const invalidRowView: ViewProps<typeof Row> = {
  children: ["child"],
  justify: "start",
  align: "stretch",
};
// @ts-expect-error Card accepts one child reference on the wire.
const invalidCardWire: WireProps<typeof Card> = { child: ["one", "two"] };
// @ts-expect-error Divider supports only horizontal and vertical axes.
const invalidDividerWire: WireProps<typeof Divider> = { axis: "diagonal" };

void [
  validTextWire,
  validTextView,
  validImageWire,
  validImageView,
  validIconView,
  validVideoView,
  validAudioPlayerView,
  validRowView,
  validColumnView,
  validListView,
  validCardView,
  validDividerView,
  invalidTextBinding,
  invalidImageFit,
  invalidTextView,
  invalidRowView,
  invalidCardWire,
  invalidDividerWire,
];
