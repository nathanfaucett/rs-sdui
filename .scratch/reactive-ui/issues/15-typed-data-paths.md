# 15: Derive data-model paths from state fields

**What to build:** Replace hand-written `DataPath` segment strings with a `#[derive(Paths)]` proc macro that reads the serde rename rules of a state struct and emits typed path builders (`TodoAppPaths`, `TodoPaths`, `SummaryPaths`, `BrowserInstancePaths`). `DataPath` loses its public named-segment input, so application code cannot write a state path string at all.

**Blocked by:** 03-component-and-function-macros

**Status:** done

- [x] `Paths` derive in `reactive-ui-macro`, re-exported as `reactive_ui::Paths`
- [x] `DataPath::segment` is macro-internal (`#[doc(hidden)]`); `index` keeps the runtime key input; `from_segments` is removed
- [x] Nested structs compose builders, `Vec` fields take a runtime key, `#[paths(skip)]` and `#[paths(leaf)]` control field shape
- [x] `apps/todo` and `apps/browser-example` derive `Paths`; hand-written builder structs are deleted
- [x] `Summary::remaining_text` becomes a state field, so the caption path is typed
- [x] `reactive_ui::write_path` builds both data-model projections at typed paths, so no data-model key is written by hand

Notes:

- Field names come from the serde rename rules (`rename_all`, per-field
  `rename`), so a rename of a state field renames its paths and nothing else
  changes.
- The summary caption was a computed display value. It now lives in `Summary`,
  and `Summary::default()` counts an empty list so the caption stays derived.
- Tests: `crates/reactive-ui/tests/paths.rs` covers nested, keyed, renamed, leaf,
  and skipped fields; the app tests assert the same paths through the resolver
  and the data model.
- Validation: `cargo test --workspace --all-features`,
  `cargo clippy --workspace --all-targets --all-features` (clean except the
  pre-existing `unicode-ident` workspace warning).

## Comments
