import { defineCatalogComponent } from "@sdui/a2ui-svelte/authoring";
import { audioPlayerSchema } from "./audio-player.schema.js";
import { buttonSchema } from "./button.schema.js";
import { cardSchema } from "./card.schema.js";
import { checkBoxSchema } from "./check-box.schema.js";
import { choicePickerSchema } from "./choice-picker.schema.js";
import { columnSchema } from "./column.schema.js";
import { dateTimeInputSchema } from "./date-time-input.schema.js";
import { dividerSchema } from "./divider.schema.js";
import { iconSchema } from "./icon.schema.js";
import { imageSchema } from "./image.schema.js";
import { listSchema } from "./list.schema.js";
import { modalSchema } from "./modal.schema.js";
import { rowSchema } from "./row.schema.js";
import { sliderSchema } from "./slider.schema.js";
import { tabsSchema } from "./tabs.schema.js";
import { textSchema } from "./text.schema.js";
import { textFieldSchema } from "./text-field.schema.js";
import { videoSchema } from "./video.schema.js";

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
