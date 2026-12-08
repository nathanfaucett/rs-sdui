import {
  createRuntimeCatalog,
  type RuntimeComponentDefinition,
} from "@sdui/a2ui-core/runtime-catalog";
import type { RuntimeCatalog } from "@sdui/a2ui-svelte/runtime-catalog";
import catalogDocument from "../catalog.json" with { type: "json" };
import { CATALOG_ID } from "./catalog-id.js";
import AudioPlayerView from "./components/AudioPlayerView.svelte";
import ButtonView from "./components/ButtonView.svelte";
import CardView from "./components/CardView.svelte";
import CheckBoxView from "./components/CheckBoxView.svelte";
import ChoicePickerView from "./components/ChoicePickerView.svelte";
import ColumnView from "./components/ColumnView.svelte";
import DateTimeInputView from "./components/DateTimeInputView.svelte";
import DividerView from "./components/DividerView.svelte";
import IconView from "./components/IconView.svelte";
import ImageView from "./components/ImageView.svelte";
import ListView from "./components/ListView.svelte";
import ModalView from "./components/ModalView.svelte";
import RowView from "./components/RowView.svelte";
import SliderView from "./components/SliderView.svelte";
import TabsView from "./components/TabsView.svelte";
import TextFieldView from "./components/TextFieldView.svelte";
import TextView from "./components/TextView.svelte";
import VideoView from "./components/VideoView.svelte";
import { basicFunctions } from "./official-functions.js";

export const basicComponents: readonly RuntimeComponentDefinition[] = [
  { name: "Text", view: TextView },
  { name: "Image", view: ImageView },
  { name: "Icon", view: IconView },
  { name: "Video", view: VideoView },
  { name: "AudioPlayer", view: AudioPlayerView },
  { name: "Row", view: RowView },
  { name: "Column", view: ColumnView },
  { name: "List", view: ListView },
  { name: "Card", view: CardView },
  { name: "Tabs", view: TabsView },
  { name: "Modal", view: ModalView },
  { name: "Divider", view: DividerView },
  { name: "Button", view: ButtonView },
  { name: "TextField", view: TextFieldView },
  { name: "CheckBox", view: CheckBoxView },
  { name: "ChoicePicker", view: ChoicePickerView },
  { name: "Slider", view: SliderView },
  { name: "DateTimeInput", view: DateTimeInputView },
];

export const basicCatalog: RuntimeCatalog = createRuntimeCatalog(
  catalogDocument,
  {
    catalogId: CATALOG_ID,
    components: basicComponents,
    functions: basicFunctions,
  },
);
export { CATALOG_ID };
