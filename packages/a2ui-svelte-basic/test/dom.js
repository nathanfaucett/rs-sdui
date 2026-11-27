import { Window } from "happy-dom";

export const window = new Window();
export const document = window.document;

const globals = {
  window,
  document,
  customElements: window.customElements,
  navigator: window.navigator,
  Node: window.Node,
  Text: window.Text,
  Comment: window.Comment,
  DocumentFragment: window.DocumentFragment,
  MutationObserver: window.MutationObserver,
  Element: window.Element,
  HTMLElement: window.HTMLElement,
  HTMLMediaElement: window.HTMLMediaElement,
  SVGElement: window.SVGElement,
  Event: window.Event,
  CustomEvent: window.CustomEvent,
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

export function target() {
  const element = document.createElement("div");
  document.body.append(element);
  return element;
}
