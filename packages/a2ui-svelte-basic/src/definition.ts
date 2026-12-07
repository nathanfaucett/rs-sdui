import { basicCatalog as officialBasicCatalog } from "@a2ui/web_core/catalogs/basic/v1";
import {
  type CatalogDefinition,
  defineCatalog,
} from "@sdui/a2ui-svelte/authoring";
import { CATALOG_ID } from "./catalog-id.ts";
import {
  AudioPlayerCatalog,
  ButtonCatalog,
  CardCatalog,
  CheckBoxCatalog,
  ChoicePickerCatalog,
  ColumnCatalog,
  DateTimeInputCatalog,
  DividerCatalog,
  IconCatalog,
  ImageCatalog,
  ListCatalog,
  ModalCatalog,
  RowCatalog,
  SliderCatalog,
  TabsCatalog,
  TextCatalog,
  TextFieldCatalog,
  VideoCatalog,
} from "./components/catalog.ts";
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
    TextCatalog,
    ImageCatalog,
    IconCatalog,
    VideoCatalog,
    AudioPlayerCatalog,
    RowCatalog,
    ColumnCatalog,
    ListCatalog,
    CardCatalog,
    TabsCatalog,
    ModalCatalog,
    DividerCatalog,
    ButtonCatalog,
    TextFieldCatalog,
    CheckBoxCatalog,
    ChoicePickerCatalog,
    SliderCatalog,
    DateTimeInputCatalog,
  ],
  definitions: [Weight],
});
