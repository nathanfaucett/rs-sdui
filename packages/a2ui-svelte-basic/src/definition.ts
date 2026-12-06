import { basicCatalog as officialBasicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import { type CatalogDefinition, defineCatalog } from "@sdui/a2ui-svelte/authoring";
import { CATALOG_ID } from "./catalog-id.ts";
import { AudioPlayer } from "./components/audio-player-schema.ts";
import { Button } from "./components/button-schema.ts";
import { Card } from "./components/card-schema.ts";
import { CheckBox } from "./components/check-box-schema.ts";
import { ChoicePicker } from "./components/choice-picker-schema.ts";
import { Column } from "./components/column-schema.ts";
import { DateTimeInput } from "./components/date-time-input-schema.ts";
import { Divider } from "./components/divider-schema.ts";
import { Icon } from "./components/icon-schema.ts";
import { Image } from "./components/image-schema.ts";
import { List } from "./components/list-schema.ts";
import { Modal } from "./components/modal-schema.ts";
import { Row } from "./components/row-schema.ts";
import { Slider } from "./components/slider-schema.ts";
import { Tabs } from "./components/tabs-schema.ts";
import { TextField } from "./components/text-field-schema.ts";
import { Text } from "./components/text-schema.ts";
import { Video } from "./components/video-schema.ts";
import { Weight } from "./weight.ts";

export { CATALOG_ID };

const officialDocument = officialBasicCatalog.toJson() as {
  instructions: string;
};

export const basicDefinition: CatalogDefinition = defineCatalog({
  catalogId: CATALOG_ID,
  title: "A2UI Basic Catalog",
  description: "Unified catalog of basic A2UI components and functions.",
  instructions: officialDocument.instructions,
  components: [
    Text,
    Image,
    Icon,
    Video,
    AudioPlayer,
    Row,
    Column,
    List,
    Card,
    Tabs,
    Modal,
    Divider,
    Button,
    TextField,
    CheckBox,
    ChoicePicker,
    Slider,
    DateTimeInput,
  ],
  definitions: [Weight],
});
