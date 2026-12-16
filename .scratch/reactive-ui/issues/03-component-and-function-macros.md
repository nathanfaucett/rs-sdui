# 03: #[component] and #[function] proc macros

**What to build:** Two proc macros in `reactive-ui-macro` crate. `#[component]` transforms `async fn Name(props: Props) -> Template` into a `ComponentBuilder` impl with tracked signal reads in `build`, fine-grained `update`, and state struct. `#[function(catalog="...")]` generates a `FunctionHandler` with typed `Input` (from args), `Output` (serialized to `FunctionResult`), and `FunctionContext { surface_id, call_id, cancel, app_ctx: C }`. Handlers collected into a per-mount `FunctionRegistry` (no global `inventory`).

**Blocked by:** 02-component-builder-trait-and-virtual-tree

**Status:** done

- [x] `#[component]` macro: parses async fn and generates `ComponentState` that retains local signals through the virtual tree, tracks binding values, and emits fine-grained diffs
- [x] `#[component]` supports generic params (e.g., `For<Item, Key>`)
- [x] `#[function(catalog="...")]` macro: derives `FunctionInput` (serde), `FunctionOutput`, injects `FunctionContext`
- [x] `FunctionRegistry::collect_from_template()` collects per-mount `#[function]` handler registrations
- [x] Macro re-exported from `reactive-ui::macros`
- [x] Integration test: `#[component] async fn Counter() …` compiles to working `ComponentBuilder`

## Comments

- `ComponentState` retains signals in the returned virtual tree instead of parsing local Rust variables into generated fields. Binding-value diffs provide the same fine-grained update behavior without async re-evaluation.
