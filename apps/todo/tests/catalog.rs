//! Generated catalog functions and nested children with the reactive builders.

use a2ui::{CheckRule, DataBinding, FunctionCall};
use reactive_ui::Paths;
use sdui_todo::basic::v1;
use serde_json::json;

/// The catalog example state the generated functions bind to.
#[allow(dead_code, reason = "fixture fields exist to declare data-model paths")]
#[derive(Clone, Debug, Default, Paths)]
struct PriceState {
    price: i64,
}

#[test]
fn generated_functions_emit_standard_function_calls() {
    let call = FunctionCall::from(
        v1::functions::format_currency("USD", price())
            .decimals(2)
            .grouping(true),
    );

    let value = serde_json::to_value(call).expect("function call must serialize");
    assert_eq!(value["@call"], json!("formatCurrency"));
    assert_eq!(value["catalogId"], json!(v1::CATALOG_ID));
    assert_eq!(
        value["args"],
        json!({
            "currency": "USD",
            "value": {"@path": "/price"},
            "decimals": 2,
            "grouping": true,
        })
    );
}

#[test]
fn generated_functions_work_as_component_inputs() {
    let text = v1::Text::new(v1::functions::format_currency("USD", price()));
    let node = reactive_ui::ComponentNode::from(text).to_data();

    assert_eq!(node.component_type, "Text");
    assert_eq!(
        node.props["text"],
        json!({
            "@call": "formatCurrency",
            "catalogId": v1::CATALOG_ID,
            "args": {"currency": "USD", "value": {"@path": "/price"}},
        })
    );
}

#[test]
fn generated_validation_functions_work_as_check_rule_conditions() {
    let rule = CheckRule::new(v1::functions::required(price())).message("Price is required");

    let value = serde_json::to_value(rule).expect("check rule must serialize");
    assert_eq!(value["condition"]["@call"], json!("required"));
    assert_eq!(
        value["condition"]["args"],
        json!({"value": {"@path": "/price"}})
    );
    assert_eq!(value["message"], json!("Price is required"));
}

/// The price path the generated functions bind to.
fn price() -> DataBinding {
    DataBinding::from(PriceState::paths().price())
}

#[test]
fn catalog_documents_cover_the_view_and_every_command() {
    let documents = sdui_todo::catalog_documents();

    assert_eq!(documents.len(), 2);
    assert_eq!(documents[0]["catalogId"], json!(v1::CATALOG_ID));
    assert_eq!(
        documents[1]["catalogId"],
        json!(sdui_todo::COMMAND_CATALOG_ID)
    );
    assert_eq!(documents[1]["protocolVersion"], json!("1.0"));
    let functions = documents[1]["functions"]
        .as_object()
        .expect("command functions");
    for name in [
        "addTodo",
        "renameTodo",
        "toggleTodo",
        "deleteTodo",
        "setFilter",
        "clearCompleted",
    ] {
        assert!(functions.contains_key(name), "missing {name}");
        assert_eq!(functions[name]["properties"]["@call"]["const"], json!(name));
        assert_eq!(functions[name]["returnType"], json!("void"));
    }
}

#[test]
fn generated_tabs_keep_named_children_in_order() {
    let tabs = v1::Tabs::new([
        v1::TabsTab::new("First", v1::Text::new("First tab content")),
        v1::TabsTab::new(
            "Second",
            v1::Column::new((
                v1::Text::new("Nested first"),
                v1::Text::new("Nested second"),
            )),
        ),
    ]);
    let node = reactive_ui::ComponentNode::from(tabs).to_data();

    assert_eq!(node.component_type, "Tabs");
    assert_eq!(node.named.len(), 2);
    let first = &node.named[0];
    assert_eq!(first.property, "tabs");
    assert_eq!(first.index, Some(0));
    assert_eq!(first.props["title"], json!("First"));
    assert_eq!(first.node.component_type, "Text");
    assert_eq!(first.node.props["text"], json!("First tab content"));
    let second = &node.named[1];
    assert_eq!(second.index, Some(1));
    assert_eq!(second.node.component_type, "Column");
    assert_eq!(second.node.children.len(), 2);
}
