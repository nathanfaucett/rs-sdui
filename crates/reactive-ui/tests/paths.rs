//! The `Paths` derive builds typed data-model paths from state structs.

use reactive_ui::{DataPath, Paths};
use serde::{Deserialize, Serialize};

/// One price line.
#[allow(dead_code, reason = "fixture fields exist to declare data-model paths")]
#[derive(Clone, Debug, Default, Deserialize, Serialize, Paths)]
struct Price {
    amount: i64,
}

/// Counts shown above a list.
#[allow(dead_code, reason = "fixture fields exist to declare data-model paths")]
#[derive(Clone, Debug, Default, Deserialize, Serialize, Paths)]
#[serde(rename_all = "camelCase")]
struct Summary {
    remaining: usize,
    has_todos: bool,
    remaining_text: String,
}

/// One selection mode.
#[allow(dead_code, reason = "fixture fields exist to declare data-model paths")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Mode {
    #[default]
    Light,
    Dark,
}

/// One whole application state.
#[allow(dead_code, reason = "fixture fields exist to declare data-model paths")]
#[derive(Clone, Debug, Default, Deserialize, Serialize, Paths)]
#[serde(rename_all = "camelCase")]
struct Cart {
    draft: String,
    prices: Vec<Price>,
    tags: Vec<String>,
    summary: Summary,
    #[serde(rename = "next-id")]
    next_key: u64,
    #[paths(skip)]
    filter: String,
}

/// Settings that hold one leaf selection.
#[allow(dead_code, reason = "fixture fields exist to declare data-model paths")]
#[derive(Clone, Debug, Default, Paths)]
struct Settings {
    #[paths(leaf)]
    mode: Mode,
    timeout: u64,
}

#[test]
fn named_fields_build_typed_paths() {
    let path = Price::paths().amount();

    assert_eq!(path.as_str(), "/amount");
    assert_eq!(path.to_string(), "/amount");
}

#[test]
fn serde_rename_all_shapes_path_segments() {
    let paths = Cart::paths();

    assert_eq!(paths.draft().as_str(), "/draft");
    assert_eq!(paths.summary().remaining().as_str(), "/summary/remaining");
    assert_eq!(
        paths.summary().remaining_text().as_str(),
        "/summary/remainingText"
    );
    assert_eq!(paths.next_key().as_str(), "/next-id");
}

#[test]
fn collections_key_by_runtime_values() {
    let paths = Cart::paths();

    assert_eq!(paths.prices(3).amount().as_str(), "/prices/3/amount");
    assert_eq!(paths.prices("3").amount().as_str(), "/prices/3/amount");
    assert_eq!(paths.tags(2).as_str(), "/tags/2");
}

#[test]
fn leaf_fields_build_paths_without_a_builder() {
    let paths = Settings::paths();

    assert_eq!(paths.mode().as_str(), "/mode");
    assert_eq!(paths.timeout().as_str(), "/timeout");
}

#[test]
fn a_path_builder_starts_at_the_data_model_root() {
    let path = Cart::paths().prices(1).amount();

    assert_eq!(path.as_str(), "/prices/1/amount");
    assert_eq!(DataPath::root().as_str(), "");
}
