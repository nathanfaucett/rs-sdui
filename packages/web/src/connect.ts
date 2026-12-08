import type {
  ComponentApi,
  MessageProcessor,
  OutboundMessageListener,
} from "@a2ui/web_core";
import { Catalog } from "@a2ui/web_core";
import { RendererToAgentMessageSchema } from "@a2ui/web_core/v1_0";
import type { Connection, Transport } from "./transport.js";

/**
 * Connects one freshly configured message processor to a transport.
 *
 * The factory runs before connecting so it can register surface listeners first.
 * After a disconnect, create a new processor and connection before accepting a snapshot.
 * The returned done promise rejects when the transport stream or processor fails.
 */
export function connectMessageProcessor<T extends ComponentApi>(
  transport: Transport,
  createProcessor: (
    outboundListener: OutboundMessageListener,
  ) => MessageProcessor<T>,
): {
  processor: MessageProcessor<T>;
  connection: Connection;
  done: Promise<void>;
} {
  let connection: Connection;
  const processor = createProcessor((message) => {
    const parsed = RendererToAgentMessageSchema.safeParse(message);
    if (parsed.success) {
      connection.send(parsed.data);
    } else {
      console.error("A2UI outbound message error", parsed.error);
    }
  });

  connection = transport.connect();
  const consume = async () => {
    try {
      const catalogs = new Map(
        (processor.catalogs ?? []).map((catalog) => [
          catalog.id,
          catalog as Catalog<ComponentApi>,
        ]),
      );
      for (const document of (await connection.catalogs) ?? []) {
        const catalog = Catalog.fromJson(
          document as Record<string, unknown>,
        ) as Catalog<ComponentApi>;
        const existing = catalogs.get(catalog.id);
        if (existing) {
          if (jsonKey(existing.toJson()) !== jsonKey(catalog.toJson())) {
            throw new Error(
              `Catalog "${catalog.id}" has conflicting documents`,
            );
          }
          // Preserve executable built-ins and attach schema-only catalogs only once.
          continue;
        }
        processor.addCatalog(catalog);
        catalogs.set(catalog.id, catalog);
      }
      for await (const message of connection.messages)
        processor.processMessages(message);
    } catch (error) {
      connection.close();
      throw error;
    }
  };
  const done = consume();
  return { processor, connection, done };
}

function jsonKey(value: unknown): string {
  if (value === null || typeof value !== "object")
    return JSON.stringify(value) as string;
  if (Array.isArray(value)) return `[${value.map(jsonKey).join(",")}]`;
  const record = value as Record<string, unknown>;
  return `{${Object.keys(record)
    .sort()
    .map((key) => `${JSON.stringify(key)}:${jsonKey(record[key])}`)
    .join(",")}}`;
}
