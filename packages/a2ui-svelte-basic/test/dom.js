import { JSDOM } from "jsdom";

const dom = new JSDOM("<!doctype html><html><body></body></html>", {
  pretendToBeVisual: true,
  url: "http://localhost/",
});

export const window = dom.window;
export const document = window.document;

const globals = {
  window,
  document,
  customElements: window.customElements,
  navigator: window.navigator,
  Node: window.Node,
  Text: window.Text,
  Comment: window.Comment,
  Document: window.Document,
  DocumentFragment: window.DocumentFragment,
  ShadowRoot: window.ShadowRoot,
  NodeFilter: window.NodeFilter,
  MutationObserver: window.MutationObserver,
  Element: window.Element,
  HTMLElement: window.HTMLElement,
  HTMLButtonElement: window.HTMLButtonElement,
  HTMLFieldSetElement: window.HTMLFieldSetElement,
  HTMLIFrameElement: window.HTMLIFrameElement,
  HTMLInputElement: window.HTMLInputElement,
  HTMLLabelElement: window.HTMLLabelElement,
  HTMLMediaElement: window.HTMLMediaElement,
  HTMLMeterElement: window.HTMLMeterElement,
  HTMLOutputElement: window.HTMLOutputElement,
  HTMLProgressElement: window.HTMLProgressElement,
  HTMLSelectElement: window.HTMLSelectElement,
  HTMLSlotElement: window.HTMLSlotElement,
  HTMLTextAreaElement: window.HTMLTextAreaElement,
  SVGElement: window.SVGElement,
  Event: window.Event,
  CustomEvent: window.CustomEvent,
  FocusEvent: window.FocusEvent,
  MouseEvent: window.MouseEvent,
  KeyboardEvent: window.KeyboardEvent,
  InputEvent: window.InputEvent,
  requestAnimationFrame: window.requestAnimationFrame.bind(window),
  cancelAnimationFrame: window.cancelAnimationFrame.bind(window),
  getComputedStyle: window.getComputedStyle.bind(window),
};
for (const [key, value] of Object.entries(globals)) {
  Object.defineProperty(globalThis, key, { configurable: true, writable: true, value });
}

if (typeof Element.prototype.getAnimations !== "function") {
  Object.defineProperty(Element.prototype, "getAnimations", {
    configurable: true,
    writable: true,
    value: () => [],
  });
}

const nativeFocus = HTMLElement.prototype.focus;
if (typeof nativeFocus === "function") {
  Object.defineProperty(HTMLElement.prototype, "focus", {
    configurable: true,
    writable: true,
    value: function (...args) {
      const popover = this.getAttribute("popover");
      if (popover === null) return nativeFocus.apply(this, args);

      this.removeAttribute("popover");
      try {
        return nativeFocus.apply(this, args);
      } finally {
        this.setAttribute("popover", popover);
      }
    },
  });
}

export function target() {
  const element = document.createElement("div");
  document.body.append(element);
  return element;
}
