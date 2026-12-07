import { defineCatalogComponent } from "@sdui/a2ui-svelte/authoring";
import { audioPlayerSchema } from "./audio-player.schema.ts";
import { buttonSchema } from "./button.schema.ts";
import { cardSchema } from "./card.schema.ts";
import { checkBoxSchema } from "./check-box.schema.ts";
import { choicePickerSchema } from "./choice-picker.schema.ts";
import { columnSchema } from "./column.schema.ts";
import { dateTimeInputSchema } from "./date-time-input.schema.ts";
import { dividerSchema } from "./divider.schema.ts";
import { iconSchema } from "./icon.schema.ts";
import { imageSchema } from "./image.schema.ts";
import { listSchema } from "./list.schema.ts";
import { modalSchema } from "./modal.schema.ts";
import { rowSchema } from "./row.schema.ts";
import { sliderSchema } from "./slider.schema.ts";
import { tabsSchema } from "./tabs.schema.ts";
import { textSchema } from "./text.schema.ts";
import { textFieldSchema } from "./text-field.schema.ts";
import { videoSchema } from "./video.schema.ts";

export const AudioPlayerCatalog = defineCatalogComponent(
  "AudioPlayer",
  audioPlayerSchema,
);
export const ButtonCatalog = defineCatalogComponent("Button", buttonSchema);
export const CardCatalog = defineCatalogComponent("Card", cardSchema);
export const CheckBoxCatalog = defineCatalogComponent(
  "CheckBox",
  checkBoxSchema,
);
export const ChoicePickerCatalog = defineCatalogComponent(
  "ChoicePicker",
  choicePickerSchema,
);
export const ColumnCatalog = defineCatalogComponent("Column", columnSchema);
export const DateTimeInputCatalog = defineCatalogComponent(
  "DateTimeInput",
  dateTimeInputSchema,
);
export const DividerCatalog = defineCatalogComponent("Divider", dividerSchema);
export const IconCatalog = defineCatalogComponent("Icon", iconSchema);
export const ImageCatalog = defineCatalogComponent("Image", imageSchema);
export const ListCatalog = defineCatalogComponent("List", listSchema);
export const ModalCatalog = defineCatalogComponent("Modal", modalSchema);
export const RowCatalog = defineCatalogComponent("Row", rowSchema);
export const SliderCatalog = defineCatalogComponent("Slider", sliderSchema);
export const TabsCatalog = defineCatalogComponent("Tabs", tabsSchema);
export const TextCatalog = defineCatalogComponent("Text", textSchema);
export const TextFieldCatalog = defineCatalogComponent(
  "TextField",
  textFieldSchema,
);
export const VideoCatalog = defineCatalogComponent("Video", videoSchema);
