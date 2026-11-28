import { type CatalogDefinition, defineCatalog } from "@sdui/a2ui-svelte/authoring";
import { CATALOG_ID } from "./catalog-id.js";
import { AudioPlayer } from "./components/audio-player.js";
import { Card } from "./components/card.js";
import { Column } from "./components/column.js";
import { Divider } from "./components/divider.js";
import { Icon } from "./components/icon.js";
import { Image } from "./components/image.js";
import { List } from "./components/list.js";
import { Row } from "./components/row.js";
import { Text } from "./components/text.js";
import { Video } from "./components/video.js";
import { Weight } from "./schemas.js";

export { CATALOG_ID };

export const basicDefinition: CatalogDefinition = defineCatalog({
  catalogId: CATALOG_ID,
  title: "A2UI Basic Catalog",
  description: "Unified catalog of basic A2UI components and functions.",
  components: [Text, Image, Icon, Video, AudioPlayer, Row, Column, List, Card, Divider],
  definitions: [Weight],
});
