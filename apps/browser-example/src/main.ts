import {
  type Connection,
  SharedWorkerTransport,
  type Transport,
  webSocketConnection,
} from "@sdui/web";
import { loadRenderer, type RendererName } from "./mount-renderer";
import "./style.css";

const instances = document.getElementById("instances");
const addButton = document.getElementById("add-instance");
const template = document.getElementById("instance-template");
if (
  !instances ||
  !(addButton instanceof HTMLButtonElement) ||
  !(template instanceof HTMLTemplateElement)
) {
  throw new Error("missing application instance controls");
}

let nextInstance = 1;
const connections = new Set<() => void>();

function workerTransport(session: string): Transport {
  return new SharedWorkerTransport(
    () =>
      new SharedWorker(new URL("./application-worker.ts", import.meta.url), {
        type: "module",
        name: `a2ui-${session}`,
      })
  );
}

function websocketTransport(session: string): Transport {
  const url = new URL("/ws", window.location.href);
  url.protocol = window.location.protocol === "https:" ? "wss:" : "ws:";
  url.searchParams.set("session", session);
  const socket = new WebSocket(url);
  return { connect: () => webSocketConnection(socket) };
}

function addInstance(): void {
  if (!instances || !(template instanceof HTMLTemplateElement)) {
    throw new Error("missing application instance template");
  }
  const content = template.content.cloneNode(true);
  if (!(content instanceof DocumentFragment)) throw new Error("invalid instance template");
  const section = content.querySelector("section");
  const title = content.querySelector("[data-title]");
  const renderer = content.querySelector("[data-renderer]");
  const backend = content.querySelector("[data-backend]");
  const session = content.querySelector("[data-session]");
  const connectivity = content.querySelector("[data-connectivity]");
  const remove = content.querySelector("[data-remove]");
  const target = content.querySelector("[data-target]");
  const status = content.querySelector("[data-status]");
  const statusDot = content.querySelector("[data-status-dot]");
  if (
    !section ||
    !title ||
    !(renderer instanceof HTMLSelectElement) ||
    !(backend instanceof HTMLSelectElement) ||
    !(session instanceof HTMLInputElement) ||
    !(connectivity instanceof HTMLButtonElement) ||
    !(remove instanceof HTMLButtonElement) ||
    !(target instanceof HTMLElement) ||
    !status ||
    !statusDot
  ) {
    throw new Error("incomplete application instance template");
  }

  title.textContent = `Instance ${nextInstance}`;
  nextInstance += 1;
  let connection: Connection | undefined;
  let disposeRenderer: (() => void) | undefined;
  let connectedBackend: string | undefined;
  let connectedRenderer: RendererName | undefined;
  let connectedSession: string | undefined;
  let rendererVersion = 0;
  let online = false;

  const setOnline = (value: boolean) => {
    online = value;
    status.textContent = online ? "Connected" : "Offline";
    statusDot.classList.toggle("bg-emerald-400", online);
    statusDot.classList.toggle("bg-slate-600", !online);
    connectivity.textContent = online ? "Go offline" : "Go online";
  };
  const disconnect = () => {
    rendererVersion += 1;
    connection?.close();
    connection = undefined;
    setOnline(false);
  };
  const connect = () => {
    const id = session.value.trim();
    if (!id) {
      session.setCustomValidity("Enter a session ID.");
      session.reportValidity();
      return;
    }

    session.setCustomValidity("");
    disconnect();
    disposeRenderer?.();
    disposeRenderer = undefined;
    target.replaceChildren();
    const version = rendererVersion;
    const selectedBackend = backend.value;
    const selectedRenderer: RendererName = renderer.value === "lit" ? "lit" : "svelte";

    void loadRenderer(selectedRenderer).then(
      (mount) => {
        if (version !== rendererVersion) return;

        const transport =
          selectedBackend === "websocket" ? websocketTransport(id) : workerTransport(id);
        const mounted = mount(target, "main", transport);
        connection = mounted.connection;
        disposeRenderer = mounted.dispose;
        connectedBackend = selectedBackend;
        connectedRenderer = selectedRenderer;
        connectedSession = id;
        setOnline(true);
        void mounted.done.then(
          () => {
            if (connection === mounted.connection) disconnect();
          },
          (error: unknown) => {
            console.error("A2UI connection failed", error);
            if (connection === mounted.connection) disconnect();
          }
        );
      },
      (error: unknown) => {
        if (version !== rendererVersion) return;
        console.error("A2UI renderer loading failed", error);
        disconnect();
      }
    );
  };

  renderer.addEventListener("change", connect);
  backend.addEventListener("change", connect);
  session.addEventListener("input", () => session.setCustomValidity(""));
  session.addEventListener("blur", () => {
    if (
      session.value.trim() !== connectedSession ||
      backend.value !== connectedBackend ||
      renderer.value !== connectedRenderer
    ) {
      connect();
    }
  });
  connectivity.addEventListener("click", () => {
    if (online) {
      disconnect();
    } else {
      connect();
    }
  });
  remove.addEventListener("click", () => {
    disconnect();
    disposeRenderer?.();
    disposeRenderer = undefined;
    connections.delete(disconnect);
    section.remove();
  });

  connections.add(disconnect);
  instances.append(content);
  connect();
}

addButton.addEventListener("click", addInstance);
window.addEventListener("pagehide", () => {
  for (const disconnect of connections) disconnect();
});

addInstance();
addInstance();
