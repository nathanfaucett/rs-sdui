# 01: Core reactive primitives

**What to build:** Thread-safe reactive primitives `Signal<T>`, `Derived<T>`, `ReadSignal<T>`, and `effect(fn)` with automatic dependency tracking and micro-task flush. Works on native via existing `MaybeSend/MaybeSync`. No hooks API—primitives are used directly in component functions.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] `Signal::new(value)` / `get()` / `set()` / `update(fn)` with dependency registration
- [x] `Derived::new(fn)` recomputes only when tracked dependencies change
- [x] `ReadSignal` derived from `Signal` (prevents external mutation)
- [x] `effect(fn)` runs once, tracks reads, re-runs on dependency change, registers cleanup on drop
- [x] Micro-task flush batches multiple `set/update` into single re-evaluation pass
- [x] Unit tests cover: dependency tracking, derived recomputation, effect cleanup, batching, `Send/Sync`
