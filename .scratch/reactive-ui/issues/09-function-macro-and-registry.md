# 09: #[function] macro + FunctionRegistry + correlation handling

**What to build:** Complete `#[function(catalog="...")]` macro generating `FunctionHandler` with typed `Input` (deserialized from `FunctionCall.args`), `Output` (serialized to `FunctionResult`), and injected `FunctionContext { surface_id, call_id, cancel: CancellationToken, app_ctx: C }`. Per-mount `FunctionRegistry` collects handlers from template at mount (no global `inventory`). Client `FunctionCallBuilder` renders standard `action: { functionCall }`. Server executes handler, returns result, client correlates via `functionCallId`.

**Blocked by:** 03-component-and-function-macros, 05-a2ui-renderer

**Status:** done

- [x] `#[function]` macro: derives the typed input, executes with the injected context, serializes the result
- [x] `FunctionRegistry` collects handlers per mount (`register`, `collect_from_template`); no global registry
- [x] Catalog function calls render as standard `action: { functionCall }` through generated catalog functions
- [x] `FunctionCallBuilder::new(name).catalog_id(id).arg(key, value)` — the generated catalog function `FunctionCall` builder covers authoring
- [x] A2UI renderer: a call executes in the registry and answers with `AgentFunctionResponse` correlated by `functionCallId`
- [x] Handler failures report the standard codes: `INVALID_FUNCTION_CALL` for unreadable arguments, `EXECUTION_ERROR` for a failed handler, `UNKNOWN_FUNCTION` for an unregistered name
- [x] Cancellation: the context carries a `CancellationToken`, and the macro checks it before the handler runs
- [x] Test: buttons call commands with typed arguments, the handler receives them, and the response carries the call ID
