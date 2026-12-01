use std::collections::BTreeMap;

use a2ui::{CheckRule, DataModel, DynamicString, Event, FunctionCall};
use sdui::A2uiData;
use sdui::{Element, EventExt, SurfaceExt};
use sdui_browser_example::basic::v1::{self, Button, ButtonVariant, Column, Tabs, TabsTab, Text};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(A2uiData, Serialize)]
struct Trip {
    name: String,
}

#[derive(A2uiData, Serialize)]
struct Booking {
    trip: Trip,
    price: u32,
}

fn confirm_button() -> impl Into<Element> + 'static {
    Button::new(
        Text::new("Confirm booking"),
        Event::new("confirm_booking")
            .context("price", Booking::paths().price())
            .on(|(): &(), _| ()),
    )
    .variant(ButtonVariant::Primary)
}

#[test]
fn generated_components_render_nested_standard_a2ui_messages() {
    let state = Booking {
        trip: Trip {
            name: "Berlin to San Francisco".to_owned(),
        },
        price: 455,
    };
    let message = v1::surface("booking")
        .root(Column::new((
            Text::new(Booking::paths().trip().name()),
            confirm_button(),
        )))
        .data_model(
            DataModel::new()
                .with("trip", json!({"name": state.trip.name}))
                .with("price", state.price),
        )
        .into_message();

    assert_eq!(
        serde_json::to_value(message).expect("message must serialize"),
        json!({
            "version": "1.0",
            "createSurface": {
                "surfaceId": "booking",
                "catalogId": v1::CATALOG_ID,
                "components": [
                    {"id": "root", "component": "Column", "children": ["root_i0", "root_i1"]},
                    {"id": "root_i0", "component": "Text", "text": {"@path": "/trip/name"}},
                    {
                        "id": "root_i1",
                        "component": "Button",
                        "child": "root_i1_k5_child",
                        "action": {
                            "event": {
                                "name": "confirm_booking",
                                "context": {"price": {"@path": "/price"}}
                            }
                        },
                        "variant": "primary"
                    },
                    {"id": "root_i1_k5_child", "component": "Text", "text": "Confirm booking"}
                ],
                "dataModel": {
                    "trip": {"name": "Berlin to San Francisco"},
                    "price": 455
                }
            }
        })
    );
}

#[test]
fn generated_tabs_reference_nested_children_without_positional_id_assumptions() {
    let message = v1::surface("tabs")
        .root(Column::new((
            Text::new("Before tabs"),
            Tabs::new([
                TabsTab::new("First", Text::new("First tab content")),
                TabsTab::new(
                    "Second",
                    Column::new((Text::new("Nested first"), Text::new("Nested second"))),
                ),
            ]),
            Text::new("After tabs"),
        )))
        .into_message();

    let message = serde_json::to_value(message).expect("message must serialize");
    let components = message["createSurface"]["components"]
        .as_array()
        .expect("surface must contain components");
    let by_id = components
        .iter()
        .filter_map(|component| Some((component["id"].as_str()?, component)))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(
        by_id.len(),
        components.len(),
        "component IDs must be unique"
    );

    let root = &components[0];
    let root_children = root["children"]
        .as_array()
        .expect("root must contain siblings and Tabs");
    assert_eq!(root_children.len(), 3);
    assert_eq!(
        by_id[root_children[0].as_str().unwrap()]["text"],
        "Before tabs"
    );
    assert_eq!(
        by_id[root_children[2].as_str().unwrap()]["text"],
        "After tabs"
    );
    let tabs_id = root_children[1]
        .as_str()
        .expect("the second root child must be Tabs");
    let tabs = by_id[tabs_id];
    assert_eq!(tabs["component"], "Tabs");
    let entries = tabs["tabs"]
        .as_array()
        .expect("Tabs must contain tab entries");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0]["title"], "First");
    assert_eq!(entries[1]["title"], "Second");

    let first_id = entries[0]["child"]
        .as_str()
        .expect("first tab must reference a child");
    let second_id = entries[1]["child"]
        .as_str()
        .expect("second tab must reference a child");
    assert_ne!(first_id, second_id);
    assert!(first_id.starts_with(&format!("{tabs_id}_")));
    assert!(second_id.starts_with(&format!("{tabs_id}_")));
    assert_eq!(by_id[first_id]["text"], "First tab content");

    let nested = by_id[second_id];
    assert_eq!(nested["component"], "Column");
    let nested_children = nested["children"]
        .as_array()
        .expect("nested tab must have children");
    assert_eq!(nested_children.len(), 2);
    assert_eq!(
        by_id[nested_children[0].as_str().unwrap()]["text"],
        "Nested first"
    );
    assert_eq!(
        by_id[nested_children[1].as_str().unwrap()]["text"],
        "Nested second"
    );
}

#[test]
fn generated_functions_emit_standard_function_calls() {
    let builder: v1::functions::FormatCurrencyFunction =
        v1::functions::format_currency("USD", Booking::paths().price())
            .decimals(2)
            .grouping(true);
    let call = FunctionCall::from(builder);

    assert_eq!(
        serde_json::to_value(call).expect("function call must serialize"),
        json!({
            "@call": "formatCurrency",
            "catalogId": v1::CATALOG_ID,
            "args": {
                "currency": "USD",
                "value": {"@path": "/price"},
                "decimals": 2,
                "grouping": true
            }
        })
    );
}

#[test]
fn generated_functions_convert_to_dynamic_strings() {
    let value = DynamicString::from(v1::functions::format_currency(
        "USD",
        Booking::paths().price(),
    ));

    assert_eq!(
        serde_json::to_value(value).expect("dynamic string must serialize"),
        json!({
            "@call": "formatCurrency",
            "catalogId": v1::CATALOG_ID,
            "args": {
                "currency": "USD",
                "value": {"@path": "/price"}
            }
        })
    );
}

#[test]
fn generated_functions_work_as_component_inputs() {
    let message = v1::surface("functions")
        .root(Column::new((
            Text::new(v1::functions::format_string("Booking ${/trip/name}")),
            Button::new(
                Text::new("Open booking"),
                v1::functions::open_url("https://example.com/booking"),
            ),
        )))
        .into_message();

    assert_eq!(
        serde_json::to_value(message).expect("message must serialize"),
        json!({
            "version": "1.0",
            "createSurface": {
                "surfaceId": "functions",
                "catalogId": v1::CATALOG_ID,
                "components": [
                    {"id": "root", "component": "Column", "children": ["root_i0", "root_i1"]},
                    {
                        "id": "root_i0",
                        "component": "Text",
                        "text": {
                            "@call": "formatString",
                            "catalogId": v1::CATALOG_ID,
                            "args": {"value": "Booking ${/trip/name}"}
                        }
                    },
                    {
                        "id": "root_i1",
                        "component": "Button",
                        "child": "root_i1_k5_child",
                        "action": {
                            "functionCall": {
                                "@call": "openUrl",
                                "catalogId": v1::CATALOG_ID,
                                "args": {"url": "https://example.com/booking"}
                            }
                        }
                    },
                    {"id": "root_i1_k5_child", "component": "Text", "text": "Open booking"}
                ]
            }
        })
    );
}

#[test]
fn generated_validation_functions_work_as_check_rule_conditions() {
    let rule = CheckRule::new(v1::functions::required(Booking::paths().price()))
        .message("Price is required");

    assert_eq!(
        serde_json::to_value(rule).expect("check rule must serialize"),
        json!({
            "condition": {
                "@call": "required",
                "catalogId": v1::CATALOG_ID,
                "args": {"value": {"@path": "/price"}}
            },
            "message": "Price is required"
        })
    );
}

#[test]
fn browser_build_uses_the_package_catalog_and_retains_attribution() {
    let build = include_str!("../build.rs");
    assert!(build.contains("packages/a2ui-svelte-basic/catalog.json"));
    assert!(!build.contains("pnpm"));

    let notice = include_str!("../BASIC-NOTICE");
    assert!(notice.contains("5ff1b05f02d39f969b52a942e78e864ef3ac01fa"));
    assert!(notice.contains("Apache License 2.0"));

    let catalog: Value = serde_json::from_str(include_str!(
        "../../../../packages/a2ui-svelte-basic/catalog.json"
    ))
    .expect("package catalog must be valid JSON");
    assert_eq!(
        catalog["components"].as_object().map(serde_json::Map::len),
        Some(18)
    );
    assert_eq!(
        catalog["functions"].as_object().map(serde_json::Map::len),
        Some(14)
    );
}
