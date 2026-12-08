# 09: #[function] macro + FunctionRegistry + correlation handling

**What to build:** Complete `#[function(catalog="...")]` macro generating `FunctionHandler` with typed `Input` (deserialize from `FunctionCall.args`), `Output` (serialize to `FunctionResult`), and injected `FunctionContext { surface_id, call_id, cancel: CancellationToken, app_ctx: C }`. Per-mount `FunctionRegistry` collects handlers from template at mount (no global `inventory`). Client `FunctionCallBuilder` renders standard `action: { functionCall }`. Server executes handler, returns result, client correlates via `functionCallId`.

**Blocked by:** 03-component-and-function-macros, 05-a2ui-renderer

**Status:** ready-for-agent

- [ ] `#[function]` macro: derives `FunctionInput` (serde), `FunctionOutput`, wraps handler with context injection
- [ ] `FunctionRegistry::collect_from_template(root_builder) -> HashMap<Key, Box<dyn FunctionExecutor>>`
- [ ] `FunctionCallBuilder::new(name).catalog(id).arg(key, value).into_message(correlation_id)`
- [ ] A2UI renderer: `CallFunction` → `CallAgentFunction`; registry executes, emits `AgentFunctionResponse`
- [ ] Client: correlation ID matches response to pending future
- [ ] Cancellation: `CancellationToken` in context, handler can check `cancel.is_cancelled()`
- [ ] Test: button calls `saveCount`, server handler receives typed args, returns `Ok(())`, client resolves future
