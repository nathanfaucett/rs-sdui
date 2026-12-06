import type { MessageProcessor } from "@a2ui/web_core";
import type { ViewComponent } from "@sdui/a2ui-svelte";
import { createContext } from "svelte";

export interface RemoteApplicationConfig {
  readonly application: string;
  readonly backend: string;
  readonly session: string;
  readonly surfaceId: string;
}

export interface RemoteApplicationSession {
  readonly processor: MessageProcessor<ViewComponent>;
  readonly connection: { close(): void };
  readonly done: Promise<void>;
}

export type RemoteApplicationFactory = (
  config: RemoteApplicationConfig
) => RemoteApplicationSession;

/** Backend-keyed transport adapters scoped to one application renderer. */
export class RemoteApplicationRegistry {
  readonly #factories = new Map<string, RemoteApplicationFactory>();

  register(backend: string, factory: RemoteApplicationFactory): this {
    if (this.#factories.has(backend)) {
      throw new Error(`Remote application backend "${backend}" is already registered`);
    }
    this.#factories.set(backend, factory);
    return this;
  }

  connect(config: RemoteApplicationConfig): RemoteApplicationSession {
    const factory = this.#factories.get(config.backend);
    if (!factory)
      throw new Error(`Remote application backend "${config.backend}" is not registered`);
    return factory(config);
  }
}

const [getRemoteApplicationRegistry, setRemoteApplicationRegistry, hasRemoteApplicationRegistry] =
  createContext<RemoteApplicationRegistry | undefined>();

export { getRemoteApplicationRegistry, hasRemoteApplicationRegistry, setRemoteApplicationRegistry };
