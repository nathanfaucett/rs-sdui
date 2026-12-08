import { MessageProcessor, type OutboundMessageListener } from "@a2ui/web_core";
import type { ViewComponent } from "@sdui/a2ui-svelte";
import { applicationCatalog } from "@sdui/a2ui-svelte-application";
import { theme } from "@sdui/a2ui-svelte-application";
import {
  A2uiApplication,
  applicationHostCatalog,
  RemoteApplicationRegistry,
} from "@sdui/a2ui-svelte-application-host";
import { basicCatalog } from "@sdui/a2ui-svelte-basic";
import {
  connectMessageProcessor,
  SharedWorkerTransport,
  type Transport,
  webSocketConnection,
} from "@sdui/web";
import { mount, unmount } from "svelte";
import "./style.css";

// Initialize theme store (applies system preference on load)
void theme;

function createProcessor(
  outboundListener: OutboundMessageListener,
): MessageProcessor<ViewComponent> {
  return new MessageProcessor(
    [basicCatalog, applicationHostCatalog, applicationCatalog],
    undefined,
    {
      unifiedOutbound: true,
      outboundListener,
      errorHandler: (error) => console.error("A2UI renderer error", error),
    },
  );
}

function workerTransport(application: string, session: string): Transport {
  if (application !== "todo")
    throw new Error(`Unknown worker application "${application}"`);
  return new SharedWorkerTransport(
    () =>
      new SharedWorker(new URL("./application-worker.ts", import.meta.url), {
        type: "module",
        name: `a2ui-${session}`,
      }),
  );
}

function websocketTransport(session: string): Transport {
  const url = new URL("/ws", window.location.href);
  url.protocol = window.location.protocol === "https:" ? "wss:" : "ws:";
  url.searchParams.set("session", session);
  return { connect: () => webSocketConnection(new WebSocket(url)) };
}

const remoteApplications = new RemoteApplicationRegistry();
remoteApplications.register("worker", ({ application, session }) =>
  connectMessageProcessor(
    workerTransport(application, session),
    createProcessor,
  ),
);
remoteApplications.register("websocket", ({ session }) =>
  connectMessageProcessor(websocketTransport(session), createProcessor),
);

const shell = connectMessageProcessor(
  new SharedWorkerTransport(
    () =>
      new SharedWorker(new URL("./shell-worker.ts", import.meta.url), {
        type: "module",
        name: "a2ui-browser-shell",
      }),
  ),
  createProcessor,
);

const app = mount(A2uiApplication, {
  target: document.body,
  props: { processor: shell.processor, surfaceId: "main", remoteApplications },
});

void shell.done.catch((error: unknown) =>
  console.error("A2UI shell connection failed", error),
);
window.addEventListener("pagehide", () => {
  shell.connection.close();
  shell.processor.dispose();
  void unmount(app);
});
