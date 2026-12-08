import type { ViewProps, WireProps } from "@sdui/a2ui-svelte/authoring";
import type { ComponentProps } from "svelte";
import type { CheckBox, CheckBoxView } from "../dist/components/check-box.js";
import type {
  ChoicePicker,
  ChoicePickerView,
} from "../dist/components/choice-picker.js";
import type {
  DateTimeInput,
  DateTimeInputView,
} from "../dist/components/date-time-input.js";
import type { Slider, SliderView } from "../dist/components/slider.js";
import type {
  TextField,
  TextFieldView,
} from "../dist/components/text-field.js";

const textFieldWire: WireProps<typeof TextField> = {
  label: { "@path": "/label" },
  value: { "@path": "/value" },
  placeholder: "Name",
  variant: "number",
};
const textFieldView: ViewProps<typeof TextField> = {
  label: "Name",
  value: "",
  setValue: (value: string) => void value,
  variant: "shortText",
};
const textFieldComponentProps: ComponentProps<typeof TextFieldView> = {
  label: "Name",
  value: "Ada",
  setValue: (value: string) => void value,
  variant: "obscured",
  isValid: false,
  validationErrors: ["Required"],
  validationResults: [{ valid: false, message: "Required", severity: "error" }],
  accessibility: {
    label: "Given name",
    description: "Enter a name",
    live: "polite",
  },
};
const concreteTextFieldValue: string = textFieldComponentProps.value;
const concreteTextFieldSetter: ((value: string) => void) | undefined =
  textFieldComponentProps.setValue;

const checkBoxWire: WireProps<typeof CheckBox> = {
  label: "Enabled",
  value: { "@path": "/enabled" },
};
const checkBoxView: ViewProps<typeof CheckBox> = {
  label: "Enabled",
  value: false,
  setValue: (value: boolean) => void value,
};
const checkBoxComponentProps: ComponentProps<typeof CheckBoxView> = {
  label: "Enabled",
  value: true,
  setValue: (value: boolean) => void value,
  isValid: true,
};
const concreteCheckBoxValue: boolean = checkBoxComponentProps.value;
const concreteCheckBoxSetter: ((value: boolean) => void) | undefined =
  checkBoxComponentProps.setValue;

const choicePickerWire: WireProps<typeof ChoicePicker> = {
  label: "Letters",
  options: [{ label: { "@path": "/alphaLabel" }, value: "alpha" }],
  value: { "@path": "/selected" },
  variant: "multipleSelection",
  displayStyle: "chips",
  filterable: true,
};
const choicePickerView: ViewProps<typeof ChoicePicker> = {
  label: "Letters",
  options: [
    { label: "Alpha", value: "alpha", setLabel: (value: string) => void value },
  ],
  value: [],
  setValue: (value: string[]) => void value,
  variant: "mutuallyExclusive",
  displayStyle: "checkbox",
  filterable: false,
};
const choicePickerComponentProps: ComponentProps<typeof ChoicePickerView> = {
  options: [{ label: "Alpha", value: "alpha" }],
  value: ["alpha"],
  setValue: (value: string[]) => void value,
  variant: "multipleSelection",
  displayStyle: "chips",
  filterable: true,
  isValid: false,
  validationErrors: ["Choose one"],
};
const concreteChoiceValue: string[] = choicePickerComponentProps.value;
const concreteChoiceSetter: ((value: string[]) => void) | undefined =
  choicePickerComponentProps.setValue;

const sliderWire: WireProps<typeof Slider> = {
  label: "Amount",
  min: 0,
  max: 1,
  steps: 4,
  value: { "@path": "/amount" },
};
const sliderView: ViewProps<typeof Slider> = {
  label: "Amount",
  min: 0,
  max: 1,
  steps: 4,
  value: 0.25,
  setValue: (value: number) => void value,
};
const sliderComponentProps: ComponentProps<typeof SliderView> = {
  min: -1,
  max: 1,
  value: 0,
  setValue: (value: number) => void value,
  isValid: true,
};
const concreteSliderValue: number = sliderComponentProps.value;
const concreteSliderSetter: ((value: number) => void) | undefined =
  sliderComponentProps.setValue;

const dateTimeWire: WireProps<typeof DateTimeInput> = {
  label: "Appointment",
  value: { "@path": "/appointment" },
  enableDate: true,
  enableTime: true,
  min: "2026-01-01T00:00",
  max: { "@path": "/latest" },
};
const dateTimeView: ViewProps<typeof DateTimeInput> = {
  label: "Appointment",
  value: "",
  setValue: (value: string) => void value,
  enableDate: true,
  enableTime: false,
  min: "2026-01-01",
  max: "2026-12-31",
};
const dateTimeComponentProps: ComponentProps<typeof DateTimeInputView> = {
  value: "2026-06-15T10:30",
  setValue: (value: string) => void value,
  enableDate: true,
  enableTime: true,
  isValid: false,
  validationErrors: ["Invalid date"],
};
const concreteDateTimeValue: string = dateTimeComponentProps.value;
const concreteDateTimeSetter: ((value: string) => void) | undefined =
  dateTimeComponentProps.setValue;

// @ts-expect-error TextField variants use the canonical enum.
const invalidTextFieldVariant: WireProps<typeof TextField>["variant"] =
  "numeric";
// @ts-expect-error Resolved TextField values are strings, not data bindings.
const invalidTextFieldValue: ViewProps<typeof TextField>["value"] = {
  "@path": "/value",
};
// @ts-expect-error TextField writes strings even for its number variant.
const invalidTextFieldSetter: ViewProps<typeof TextField>["setValue"] = (
  value: number,
) => void value;
// @ts-expect-error CheckBox values are booleans, not truthy numbers.
const invalidCheckBoxValue: WireProps<typeof CheckBox>["value"] = 0;
// @ts-expect-error CheckBox setters write booleans.
const invalidCheckBoxSetter: ViewProps<typeof CheckBox>["setValue"] = (
  value: string,
) => void value;
type ChoicePickerOptionValue = NonNullable<
  WireProps<typeof ChoicePicker>["options"]
>[number]["value"];
// @ts-expect-error ChoicePicker option values require stable literal strings.
const invalidChoiceOptionValue: ChoicePickerOptionValue = { "@path": "/value" };
// @ts-expect-error Resolved ChoicePicker values are string arrays.
const invalidChoiceValue: ViewProps<typeof ChoicePicker>["value"] = "alpha";
// @ts-expect-error Slider writes numbers, not DOM strings.
const invalidSliderSetter: ViewProps<typeof Slider>["setValue"] = (
  value: string,
) => void value;
// @ts-expect-error Slider steps are numbers.
const invalidSliderSteps: WireProps<typeof Slider>["steps"] = "four";
// @ts-expect-error DateTimeInput values use ISO strings.
const invalidDateTimeValue: ViewProps<typeof DateTimeInput>["value"] =
  new Date();
// @ts-expect-error DateTimeInput setters write ISO strings.
const invalidDateTimeSetter: ViewProps<typeof DateTimeInput>["setValue"] = (
  value: Date,
) => void value;

void [
  textFieldWire,
  textFieldView,
  textFieldComponentProps,
  concreteTextFieldValue,
  concreteTextFieldSetter,
  checkBoxWire,
  checkBoxView,
  checkBoxComponentProps,
  concreteCheckBoxValue,
  concreteCheckBoxSetter,
  choicePickerWire,
  choicePickerView,
  choicePickerComponentProps,
  concreteChoiceValue,
  concreteChoiceSetter,
  sliderWire,
  sliderView,
  sliderComponentProps,
  concreteSliderValue,
  concreteSliderSetter,
  dateTimeWire,
  dateTimeView,
  dateTimeComponentProps,
  concreteDateTimeValue,
  concreteDateTimeSetter,
  invalidTextFieldVariant,
  invalidTextFieldValue,
  invalidTextFieldSetter,
  invalidCheckBoxValue,
  invalidCheckBoxSetter,
  invalidChoiceOptionValue,
  invalidChoiceValue,
  invalidSliderSetter,
  invalidSliderSteps,
  invalidDateTimeValue,
  invalidDateTimeSetter,
];
