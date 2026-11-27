import { effect, getValue, peekValue, type Signal } from "@a2ui/web_core";
import { createSubscriber } from "svelte/reactivity";

export class SignalValue<T> {
  readonly #signal: Signal<T>;
  readonly #subscribe: () => void;

  constructor(signal: Signal<T>) {
    this.#signal = signal;
    this.#subscribe = createSubscriber((update) =>
      effect(() => {
        getValue(this.#signal);
        update();
      })
    );
  }

  get current(): T {
    this.#subscribe();
    return peekValue(this.#signal);
  }
}
