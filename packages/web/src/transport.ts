import type { AgentToRendererMessage, RendererToAgentMessage } from "@a2ui/web_core/v1_0";

type TransportKind = "websocket" | "sse" | "shared-worker" | "local";
type TransportOperation = "open" | "receive" | "send" | "runtime";

export class TransportError extends Error {
  readonly transport: TransportKind;
  readonly operation: TransportOperation;

  constructor(
    message: string,
    transport: TransportKind,
    operation: TransportOperation,
    options?: ErrorOptions
  ) {
    super(message, options);
    this.name = "TransportError";
    this.transport = transport;
    this.operation = operation;
  }
}

export interface AgentMessageStream {
  messages: AsyncIterable<AgentToRendererMessage>;
  publish(message: AgentToRendererMessage): void;
  close(): void;
  fail(error: unknown): void;
}

export interface Connection {
  /** Standard catalog documents sent before the first A2UI message, when provided. */
  catalogs?: Promise<unknown[]>;
  messages: AsyncIterable<AgentToRendererMessage>;
  send(message: RendererToAgentMessage): void;
  close(): void;
}

export interface Transport {
  connect(): Connection;
}

export interface LocalStreamOptions {
  messages: readonly AgentToRendererMessage[];
  handleMessage(message: RendererToAgentMessage): AgentToRendererMessage[];
}

export function createAgentMessageStream(): AgentMessageStream {
  let controller: ReadableStreamDefaultController<AgentToRendererMessage> | undefined;
  let closed = false;
  const stream = new ReadableStream<AgentToRendererMessage>({
    start(streamController) {
      controller = streamController;
    },
    cancel() {
      closed = true;
    },
  });
  const messages: AsyncIterable<AgentToRendererMessage> = {
    async *[Symbol.asyncIterator]() {
      const reader = stream.getReader();
      try {
        for (let next = await reader.read(); !next.done; next = await reader.read()) {
          yield next.value;
        }
      } finally {
        reader.releaseLock();
      }
    },
  };

  return {
    messages,
    publish(message) {
      if (!closed) controller?.enqueue(message);
    },
    close() {
      if (closed) return;
      closed = true;
      controller?.close();
    },
    fail(error) {
      if (closed) return;
      closed = true;
      controller?.error(error);
    },
  };
}

export class LocalStreamTransport implements Transport {
  private activeStream: AbortController | undefined;
  private readonly handleMessage: (message: RendererToAgentMessage) => AgentToRendererMessage[];
  private readonly initialMessages: readonly AgentToRendererMessage[];
  private stream: AgentMessageStream | undefined;
  private surfaceCreated: boolean = false;
  private surfaceId: string | undefined;

  constructor(options: LocalStreamOptions) {
    this.handleMessage = options.handleMessage;
    this.initialMessages = options.messages;
  }

  connect(): Connection {
    const stream = createAgentMessageStream();
    this.stream = stream;
    let closed = false;

    const finish = (error?: TransportError): void => {
      if (closed) return;
      closed = true;
      this.activeStream?.abort();
      this.activeStream = undefined;
      this.surfaceCreated = false;
      this.surfaceId = undefined;
      if (error === undefined) {
        stream.close();
      } else {
        stream.fail(error);
      }
      if (this.stream === stream) this.stream = undefined;
    };

    const connection: Connection = {
      messages: stream.messages,
      send: (message) => {
        if (closed) return;
        try {
          for (const update of this.handleMessage(message)) stream.publish(update);
        } catch (error) {
          finish(
            new TransportError("A2UI local message failed", "local", "send", {
              cause: error,
            })
          );
        }
      },
      close: () => finish(),
    };

    void this.replay().catch((error: unknown) => {
      finish(
        new TransportError("A2UI local replay failed", "local", "receive", {
          cause: error,
        })
      );
    });
    return connection;
  }

  async replay(): Promise<void> {
    const stream = this.stream;
    if (!stream) return;

    this.activeStream?.abort();
    const currentStream = new AbortController();
    this.activeStream = currentStream;

    try {
      if (this.surfaceCreated) {
        if (this.surfaceId !== undefined) {
          stream.publish({
            version: "1.0",
            deleteSurface: { surfaceId: this.surfaceId },
          });
        }
        this.surfaceCreated = false;
        this.surfaceId = undefined;
      }

      for (const message of this.initialMessages) {
        // Yield without timing so closing or replaying can cancel between messages.
        await Promise.resolve();
        currentStream.signal.throwIfAborted();
        stream.publish(message);
        if ("createSurface" in message) {
          this.surfaceCreated = true;
          this.surfaceId = message.createSurface.surfaceId;
        }
      }
    } catch (error) {
      if (!currentStream.signal.aborted) throw error;
    } finally {
      if (this.activeStream === currentStream) this.activeStream = undefined;
    }
  }
}
