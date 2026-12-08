# 03: #[component] and #[function] proc macros

**What to build:** Two proc macros in `reactive-ui-macro` crate. `#[component]` transforms `async fn Name(props: Props) -> Template` into a `ComponentBuilder` impl with tracked signal reads in `build`, fine-grained `update`, and state struct. `#[function(catalog="...")]` generates a `FunctionHandler` with typed `Input` (from args), `Output` (serialized to `FunctionResult`), and `FunctionContext { surface_id, call_id, cancel, app_ctx: C }`. Handlers collected into a per-mount `FunctionRegistry` (no global `inventory`).

**Blocked by:** 02-component-builder-trait-and-virtual-tree

**Status:** ready-for-agent

- [ ] `#[component]` macro: parses async fn, generates `State` struct with `Signal` fields for each local signal, `build` tracks reads via thread-local `ReactiveContext`, `update` re-executes tracked region and diffs messages
- [ ] `#[component]` supports generic params (e.g., `For<Item, Key>`)
- [ ] `#[function(catalog="...")]` macro: derives `FunctionInput` from fn args (serde), `FunctionOutput` from return type, injects `FunctionContext`
- [ ] `FunctionRegistry::collect_from_template()` extracts all `#[function]` handlers from a component tree at mount
- [ ] Macro re-exported from `reactive-ui::macros`
- [ ] Integration test: `#[component] async fn Counter() …` compiles to working `ComponentBuilder`
