import { basicCatalog as officialBasicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import { type CatalogDefinition, defineCatalog } from "@sdui/a2ui-svelte/authoring";
import { CATALOG_ID } from "./catalog-id.js";
import { AudioPlayer } from "./components/audio-player.js";
import { Button } from "./components/button.js";
import { Card } from "./components/card.js";
import { CheckBox } from "./components/check-box.js";
import { ChoicePicker } from "./components/choice-picker.js";
import { Column } from "./components/column.js";
import { DateTimeInput } from "./components/date-time-input.js";
import { Divider } from "./components/divider.js";
import { Icon } from "./components/icon.js";
import { Image } from "./components/image.js";
import { List } from "./components/list.js";
import { Modal } from "./components/modal.js";
import { Row } from "./components/row.js";
import { Slider } from "./components/slider.js";
import { Tabs } from "./components/tabs.js";
import { Text } from "./components/text.js";
import { TextField } from "./components/text-field.js";
import { Video } from "./components/video.js";
import { Weight } from "./schemas.js";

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
