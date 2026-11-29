<script lang="ts">
import { Trash2, Wifi, WifiOff } from "@lucide/svelte";
import {
  BasicButton,
  ChoicePickerView,
  TextFieldView,
} from "@sdui/a2ui-svelte-basic/controls";
import {
  type Connection,
  SharedWorkerTransport,
  type Transport,
  webSocketConnection,
} from "@sdui/web";
import { onMount } from "svelte";
import { mountSvelteA2ui } from "./mount-a2ui-svelte.js";

type Backend = "worker" | "websocket";

const backendOptions = [
  { label: "WASM SharedWorker", value: "worker" },
  { label: "Rust WebSocket", value: "websocket" },
];

let { id, onRemove }: { id: number; onRemove: () => void } = $props();
let backend = $state<Backend>("worker");
let session = $state("browser-example");
let sessionError = $state("");
let online = $state(false);
let target: HTMLElement;
let connection: Connection | undefined;
let disposeRenderer: (() => void) | undefined;
let connectedBackend: Backend | undefined;
let connectedSession: string | undefined;

function workerTransport(sessionId: string): Transport {
  return new SharedWorkerTransport(
    () =>
      new SharedWorker(new URL("./application-worker.ts", import.meta.url), {
        type: "module",
        name: `a2ui-${sessionId}`,
      })
  );
}

function websocketTransport(sessionId: string): Transport {
  const url = new URL("/ws", window.location.href);
  url.protocol = window.location.protocol === "https:" ? "wss:" : "ws:";
  url.searchParams.set("session", sessionId);
  const socket = new WebSocket(url);
  return { connect: () => webSocketConnection(socket) };
}

function disconnect() {
  connection?.close();
  connection = undefined;
  online = false;
}

function dispose() {
  disconnect();
  disposeRenderer?.();
  disposeRenderer = undefined;
}

function connect() {
  const sessionId = session.trim();
  if (!sessionId) {
    sessionError = "Enter a session ID.";
    return;
  }

  sessionError = "";
  disconnect();
  disposeRenderer?.();
  disposeRenderer = undefined;
  target.replaceChildren();
  const selectedBackend = backend;
  const transport =
    selectedBackend === "websocket" ? websocketTransport(sessionId) : workerTransport(sessionId);
  const mounted = mountSvelteA2ui(target, "main", transport);
  connection = mounted.connection;
  disposeRenderer = mounted.dispose;
  connectedBackend = selectedBackend;
  connectedSession = sessionId;
  online = true;
  void mounted.done.then(
    () => {
      if (connection === mounted.connection) disconnect();
    },
    (error: unknown) => {
      console.error("A2UI connection failed", error);
      if (connection === mounted.connection) disconnect();
    }
  );
}

function changeBackend(values: string[]) {
  const value = values[0];
  if (value !== "worker" && value !== "websocket") return;
  backend = value;
  connect();
}

function maybeReconnect() {
  if (session.trim() !== connectedSession || backend !== connectedBackend) connect();
}

onMount(() => {
  connect();
  return dispose;
});
</script>

<svelte:window onpagehide={disconnect} />

<section class="overflow-hidden rounded-(--ui-radius) border bg-card text-card-foreground shadow-sm">
  <div class="border-b px-5 py-4">
    <div class="flex items-start justify-between gap-4">
      <div>
        <h2 data-title class="text-sm font-semibold">Instance {id}</h2>
        <p class="mt-1 flex items-center gap-2 text-xs text-(--ui-muted-foreground)">
          <span
            data-status-dot
            class={["size-1.5 rounded-full", online ? "bg-(--ui-primary)" : "bg-(--ui-muted)"]}
            aria-hidden="true"
          ></span>
          <span data-status>{online ? "Connected" : "Offline"}</span>
        </p>
      </div>
      <BasicButton type="button" data-remove onclick={onRemove}>
        <Trash2 size={14} aria-hidden="true" />
        Remove
      </BasicButton>
    </div>

    <div class="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-2">
      <div data-backend>
        <ChoicePickerView
          label="Backend"
          options={backendOptions}
          value={[backend]}
          setValue={changeBackend}
          variant="mutuallyExclusive"
          displayStyle="chips"
          filterable={false}
        />
      </div>

      <div data-session onfocusout={maybeReconnect}>
        <TextFieldView
          label="Session ID"
          value={session}
          setValue={(value) => {
            session = value.slice(0, 128);
            sessionError = "";
          }}
          variant="shortText"
          isValid={sessionError === ""}
          validationErrors={sessionError ? [sessionError] : []}
        />
      </div>

      <BasicButton
        type="button"
        data-connectivity
        class="sm:self-end"
        onclick={online ? disconnect : connect}
      >
        {#if online}
          <WifiOff size={16} aria-hidden="true" />
          Go offline
        {:else}
          <Wifi size={16} aria-hidden="true" />
          Go online
        {/if}
      </BasicButton>
    </div>
  </div>

  <div data-target bind:this={target} class="p-5 sm:p-6"></div>
</section>
