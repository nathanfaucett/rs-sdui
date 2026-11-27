import {
  createRuntimeCatalog,
  type RuntimeComponentDefinition,
} from "@sdui/a2ui-svelte/runtime-catalog";
import catalogDocument from "../catalog.json" with { type: "json" };
import { CATALOG_ID } from "./catalog-id.js";
import AudioPlayerView from "./components/AudioPlayerView.svelte";
import CardView from "./components/CardView.svelte";
import ColumnView from "./components/ColumnView.svelte";
import DividerView from "./components/DividerView.svelte";
import IconView from "./components/IconView.svelte";
import ImageView from "./components/ImageView.svelte";
import ListView from "./components/ListView.svelte";
import RowView from "./components/RowView.svelte";
import TextView from "./components/TextView.svelte";
import VideoView from "./components/VideoView.svelte";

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
  { name: "Divider", view: DividerView },
];

export const basicCatalog = createRuntimeCatalog(catalogDocument, {
  catalogId: CATALOG_ID,
  components: basicComponents,
});
export { CATALOG_ID };
