import type { ComponentApi, MessageProcessor } from "@a2ui/web_core";
import type { Connection } from "@sdui/web";

export interface MountedA2ui<T extends ComponentApi> {
  processor: MessageProcessor<T>;
  connection: Connection;
  done: Promise<void>;
  dispose(): void;
}
