# 04: In-memory transport + test loop harness

**What to build:** `InMemoryTransport` connecting two `Renderer`s via `mpsc` channels (local ↔ remote). Test harness `ReactiveInstance` with single seam `update(&State) -> RenderOutput` that drives the in-memory A2UI renderer + transport loop. Feeds simulated client messages (function calls, signal updates) and captures outbound A2UI messages for assertions.

**Blocked by:** 02-component-builder-trait-and-virtual-tree

**Status:** ready-for-agent

- [ ] `InMemoryTransport` implements `Transport` trait: `send`, `receive`, `close` over cross-connected channels
- [ ] `TransportMessage::Update(Vec<ComponentMessage>)` + `Control` variants
- [ ] `ReactiveInstance::new(root_builder, props, renderer, transport)` — mounts, returns handle
- [ ] `instance.update(new_state)` drives: `ComponentInstance.update` → renderer → transport → remote renderer → back
- [ ] `instance.snapshot()` returns current `CreateSurface` messages from renderer
- [ ] Test utilities: `assert_createSurface`, `assert_updateComponents`, `assert_updateDataModel`, `assert_function_call`
- [ ] All integration tests from spec (mount IDs, Show swap, For diff, function correlation, snapshot) use this harness
