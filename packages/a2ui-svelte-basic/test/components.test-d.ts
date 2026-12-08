import type { ComponentNode } from "@a2ui/web_core";
import type { ViewProps, WireProps } from "@sdui/a2ui-svelte/authoring";
import type { ComponentProps } from "svelte";
import type { SharedViewProps } from "../dist/accessibility.js";
import type {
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

type Equal<Left, Right> =
  (<Type>() => Type extends Left ? 1 : 2) extends <Type>() => Type extends Right
    ? 1
    : 2
    ? true
    : false;
type Assert<Value extends true> = Value;
type Simplify<Value> = { [Key in keyof Value]: Value[Key] } & {};
type IsAny<Value> = 0 extends 1 & Value ? true : false;
type ContainsAny<Value> =
  IsAny<Value> extends true
    ? true
    : Value extends ComponentNode
      ? false
      : Value extends (...args: never[]) => unknown
        ? false
        : Value extends readonly (infer Item)[]
          ? ContainsAny<Item>
          : Value extends object
            ? true extends {
                [Key in keyof Value]: ContainsAny<Value[Key]>;
              }[keyof Value]
              ? true
              : false
            : false;
export type TextViewContract = Assert<
  Equal<
    Simplify<ComponentProps<typeof TextView>>,
    Simplify<ViewProps<typeof Text> & SharedViewProps>
  >
>;
export type ImageViewContract = Assert<
  Equal<
    Simplify<ComponentProps<typeof ImageView>>,
    Simplify<ViewProps<typeof Image> & SharedViewProps>
  >
>;
export type IconViewContract = Assert<
  Equal<
    Simplify<ComponentProps<typeof IconView>>,
    Simplify<ViewProps<typeof Icon> & SharedViewProps>
  >
>;
export type VideoViewContract = Assert<
  Equal<
    Simplify<ComponentProps<typeof VideoView>>,
    Simplify<ViewProps<typeof Video> & SharedViewProps>
  >
>;
export type AudioPlayerViewContract = Assert<
  Equal<
    Simplify<ComponentProps<typeof AudioPlayerView>>,
    Simplify<ViewProps<typeof AudioPlayer> & SharedViewProps>
  >
>;
export type RowViewContract = Assert<
  Equal<
    Simplify<ComponentProps<typeof RowView>>,
    Simplify<ViewProps<typeof Row> & SharedViewProps>
  >
>;
export type ColumnViewContract = Assert<
  Equal<
    Simplify<ComponentProps<typeof ColumnView>>,
    Simplify<ViewProps<typeof Column> & SharedViewProps>
  >
>;
export type ListViewContract = Assert<
  Equal<
    Simplify<ComponentProps<typeof ListView>>,
    Simplify<ViewProps<typeof List> & SharedViewProps>
  >
>;
export type CardViewContract = Assert<
  Equal<
    Simplify<ComponentProps<typeof CardView>>,
    Simplify<ViewProps<typeof Card> & SharedViewProps>
  >
>;
export type DividerViewContract = Assert<
  Equal<
    Simplify<ComponentProps<typeof DividerView>>,
    Simplify<ViewProps<typeof Divider> & SharedViewProps>
  >
>;

export type TextWireHasNoAny = Assert<
  Equal<ContainsAny<WireProps<typeof Text>>, false>
>;
export type ImageWireHasNoAny = Assert<
  Equal<ContainsAny<WireProps<typeof Image>>, false>
>;
export type IconWireHasNoAny = Assert<
  Equal<ContainsAny<WireProps<typeof Icon>>, false>
>;
export type VideoWireHasNoAny = Assert<
  Equal<ContainsAny<WireProps<typeof Video>>, false>
>;
export type AudioPlayerWireHasNoAny = Assert<
  Equal<ContainsAny<WireProps<typeof AudioPlayer>>, false>
>;
export type RowWireHasNoAny = Assert<
  Equal<ContainsAny<WireProps<typeof Row>>, false>
>;
export type ColumnWireHasNoAny = Assert<
  Equal<ContainsAny<WireProps<typeof Column>>, false>
>;
export type ListWireHasNoAny = Assert<
  Equal<ContainsAny<WireProps<typeof List>>, false>
>;
export type CardWireHasNoAny = Assert<
  Equal<ContainsAny<WireProps<typeof Card>>, false>
>;
export type DividerWireHasNoAny = Assert<
  Equal<ContainsAny<WireProps<typeof Divider>>, false>
>;
export type TextViewHasNoAny = Assert<
  Equal<ContainsAny<ViewProps<typeof Text>>, false>
>;
export type ImageViewHasNoAny = Assert<
  Equal<ContainsAny<ViewProps<typeof Image>>, false>
>;
export type IconViewHasNoAny = Assert<
  Equal<ContainsAny<ViewProps<typeof Icon>>, false>
>;
export type VideoViewHasNoAny = Assert<
  Equal<ContainsAny<ViewProps<typeof Video>>, false>
>;
export type AudioPlayerViewHasNoAny = Assert<
  Equal<ContainsAny<ViewProps<typeof AudioPlayer>>, false>
>;
export type DividerViewHasNoAny = Assert<
  Equal<ContainsAny<ViewProps<typeof Divider>>, false>
>;
export type RowViewHasNoAny = Assert<
  Equal<ContainsAny<ViewProps<typeof Row>>, false>
>;
export type ColumnViewHasNoAny = Assert<
  Equal<ContainsAny<ViewProps<typeof Column>>, false>
>;
export type ListViewHasNoAny = Assert<
  Equal<ContainsAny<ViewProps<typeof List>>, false>
>;
export type CardViewHasNoAny = Assert<
  Equal<ContainsAny<ViewProps<typeof Card>>, false>
>;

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
const validAudioPlayerView: ViewProps<typeof AudioPlayer> = {
  url: "/audio.mp3",
};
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
const validDividerView: ViewProps<typeof Divider> = {
  axis: "vertical",
  weight: 0,
};

// @ts-expect-error A data binding requires a path.
const invalidTextBinding: WireProps<typeof Text> = { text: {} };
// @ts-expect-error Image fit values use the canonical enum.
const invalidImageFit: WireProps<typeof Image> = {
  url: "/image.png",
  fit: "scale-down",
};
// @ts-expect-error Resolved Text props include the default output variant.
const invalidTextView: ViewProps<typeof Text> = { text: "Ready" };
// @ts-expect-error Layout children are resolved component nodes, not wire strings.
const invalidRowChildren: ViewProps<typeof Row>["children"] = ["child"];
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
  invalidRowChildren,
  invalidCardWire,
  invalidDividerWire,
];
