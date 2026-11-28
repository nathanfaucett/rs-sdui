import type { ComponentNode, NodeAction } from "@a2ui/web_core";
import type { ViewProps, WireProps } from "@sdui/a2ui-svelte/authoring";
import type { ComponentProps } from "svelte";
import type { Button, ButtonView } from "../dist/components/button.js";
import type { Modal, ModalView } from "../dist/components/modal.js";
import type { Tabs, TabsView } from "../dist/components/tabs.js";

declare const child: ComponentNode;
declare const action: NodeAction;

const buttonWire: WireProps<typeof Button> = {
  child: "label",
  action: { event: { name: "save" } },
  "@checks": [{ condition: { "@call": "required" }, message: "Unavailable" }],
};
const buttonView: ViewProps<typeof Button> = {
  child,
  action,
  variant: "default",
  weight: 0,
};
const buttonComponentProps: ComponentProps<typeof ButtonView> = {
  child,
  action,
  variant: "borderless",
  isValid: false,
  validationErrors: ["Unavailable"],
  validationResults: [{ valid: false, message: "Unavailable", severity: "error" }],
  accessibility: { label: "Save", description: "Save the record", live: "polite" },
};
const concreteAction: NodeAction = buttonComponentProps.action;
const concreteButtonChild: ComponentNode = buttonComponentProps.child;

const tabsWire: WireProps<typeof Tabs> = {
  tabs: [{ title: { "@path": "/title" }, child: "content" }],
};
const tabsView: ViewProps<typeof Tabs> = {
  tabs: [
    {
      title: "First",
      child,
      setTitle: (value: string) => void value,
    },
  ],
  weight: 0,
};
const tabsComponentProps: ComponentProps<typeof TabsView> = {
  tabs: [{ title: "First", child }],
  accessibility: { label: "Sections", description: "Content sections", hidden: false },
};
const concreteTabTitle: string = tabsComponentProps.tabs[0].title;
const concreteTabChild: ComponentNode = tabsComponentProps.tabs[0].child;

const modalWire: WireProps<typeof Modal> = { trigger: "open", content: "details" };
const modalView: ViewProps<typeof Modal> = { trigger: child, content: child, weight: 0 };
const modalComponentProps: ComponentProps<typeof ModalView> = {
  trigger: child,
  content: child,
  accessibility: { label: "Details", description: "Record details" },
};
const concreteTrigger: ComponentNode = modalComponentProps.trigger;
const concreteContent: ComponentNode = modalComponentProps.content;

// @ts-expect-error Button variants use the canonical enum.
const invalidButtonVariant: WireProps<typeof Button> = {
  child: "label",
  action: { event: { name: "save" } },
  variant: "secondary",
};
// @ts-expect-error Resolved Button children are component nodes, not wire strings.
const invalidButtonChild: ViewProps<typeof Button> = {
  child: "label",
  action,
  variant: "default",
};
// @ts-expect-error Resolved tab titles are strings, not data bindings.
const invalidTabTitle: ViewProps<typeof Tabs> = {
  tabs: [{ title: { "@path": "/title" }, child }],
};
// @ts-expect-error Modal requires resolved trigger and content nodes.
const invalidModalChildren: ViewProps<typeof Modal> = { trigger: "open", content: "details" };

void [
  buttonWire,
  buttonView,
  buttonComponentProps,
  concreteAction,
  concreteButtonChild,
  tabsWire,
  tabsView,
  tabsComponentProps,
  concreteTabTitle,
  concreteTabChild,
  modalWire,
  modalView,
  modalComponentProps,
  concreteTrigger,
  concreteContent,
  invalidButtonVariant,
  invalidButtonChild,
  invalidTabTitle,
  invalidModalChildren,
];
