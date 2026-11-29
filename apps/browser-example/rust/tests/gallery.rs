use std::collections::{BTreeMap, BTreeSet};

use a2ui::{ActionEvent, ActionMessage, AgentToRendererMessage, ProtocolVersion};
use futures::executor::block_on;
use sdui::Application;
use sdui_browser_example::{SURFACE_ID, TodoApp, application, basic::v1};
use serde_json::{Map, Value, json};

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "the test verifies the complete Basic contract"
)]
fn gallery_snapshot_covers_the_complete_basic_contract() {
    let mut app = application();
    let initial = app.start().expect("initial Todo view must be valid");
    let gallery = serde_json::to_value(&initial[0]).expect("initial surface must serialize");
    assert!(
        gallery
            .pointer("/createSurface/dataModel/gallery")
            .is_some()
    );
    assert_eq!(gallery["version"], "1.0");
    assert_eq!(gallery["createSurface"]["surfaceId"], SURFACE_ID);
    assert_eq!(gallery["createSurface"]["catalogId"], v1::CATALOG_ID);

    let components = gallery["createSurface"]["components"]
        .as_array()
        .expect("gallery must contain a standard flat component list");
    let names = components
        .iter()
        .filter_map(|component| component["component"].as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        names,
        BTreeSet::from([
            "Text",
            "Image",
            "Icon",
            "Video",
            "AudioPlayer",
            "Row",
            "Column",
            "List",
            "Card",
            "Tabs",
            "Modal",
            "Divider",
            "Button",
            "TextField",
            "CheckBox",
            "ChoicePicker",
            "Slider",
            "DateTimeInput",
        ])
    );

    let mut calls = BTreeSet::new();
    collect_values_for_key(&gallery, "@call", &mut calls);
    assert_eq!(
        calls,
        BTreeSet::from([
            "required".to_owned(),
            "regex".to_owned(),
            "length".to_owned(),
            "numeric".to_owned(),
            "email".to_owned(),
            "formatString".to_owned(),
            "formatNumber".to_owned(),
            "formatCurrency".to_owned(),
            "formatDate".to_owned(),
            "pluralize".to_owned(),
            "openUrl".to_owned(),
            "and".to_owned(),
            "or".to_owned(),
            "not".to_owned(),
        ])
    );

    let mut bindings = BTreeSet::new();
    collect_values_for_key(&gallery, "@path", &mut bindings);
    collect_format_string_paths(&gallery, &mut bindings);
    bindings.retain(|path| path.starts_with("/gallery/"));
    assert_eq!(
        bindings,
        BTreeSet::from([
            "/gallery/text".to_owned(),
            "/gallery/accepted".to_owned(),
            "/gallery/choices".to_owned(),
            "/gallery/amount".to_owned(),
            "/gallery/count".to_owned(),
            "/gallery/timestamp".to_owned(),
            "/gallery/imageUrl".to_owned(),
            "/gallery/modalOpenings".to_owned(),
        ])
    );

    let data_model = &gallery["createSurface"]["dataModel"];
    for path in &bindings {
        assert!(
            data_model.pointer(path).is_some(),
            "initial data model must contain bound path {path}"
        );
    }
    assert_eq!(
        data_model
            .pointer("/gallery/modalOpenings")
            .and_then(Value::as_u64),
        Some(0)
    );

    let mut checks = Vec::new();
    collect_arrays_for_key(&gallery, "@checks", &mut checks);
    assert!(checks.len() >= 3, "inputs and actions must expose checks");
    assert!(components.iter().any(|component| {
        component
            .pointer("/action/functionCall/@call")
            .and_then(Value::as_str)
            == Some("openUrl")
    }));

    let tabs = components
        .iter()
        .find(|component| component["component"] == "Tabs")
        .expect("gallery must contain Tabs");
    let by_id = components
        .iter()
        .filter_map(|component| Some((component["id"].as_str()?, component)))
        .collect::<BTreeMap<_, _>>();
    let tabs_id = tabs["id"].as_str().expect("Tabs must have a generated ID");
    let entries = tabs["tabs"].as_array().expect("Tabs must contain entries");
    assert_eq!(entries.len(), 2);
    for (entry, title, text) in [
        (&entries[0], "Gallery", "Basic Catalog Gallery"),
        (
            &entries[1],
            "Messages",
            "Every control uses standard A2UI messages",
        ),
    ] {
        assert_eq!(entry["title"], title);
        let child_id = entry["child"]
            .as_str()
            .expect("tab must reference its child");
        assert!(child_id.starts_with(&format!("{tabs_id}_")));
        let child = by_id
            .get(child_id)
            .expect("tab child reference must resolve");
        assert_eq!(child["component"], "Text");
        assert_eq!(child["text"], text);
    }
}

#[test]
fn gallery_actions_round_trip_and_return_to_the_same_todo_application() {
    let mut app = application();
    let initial = app.start().expect("initial Todo view must be valid");
    let todo = serde_json::to_value(&initial[0]).expect("Todo snapshot must serialize");
    dispatch(&mut app, &todo, "show_gallery");
    assert_eq!(
        snapshot(&app).pointer("/createSurface/dataModel/galleryVisible"),
        Some(&Value::Bool(true))
    );

    let gallery = snapshot(&app);
    dispatch(&mut app, &gallery, "gallery_modal");
    assert_eq!(
        snapshot(&app)
            .pointer("/createSurface/dataModel/gallery/modalOpenings")
            .and_then(Value::as_u64),
        Some(1)
    );

    let opened = snapshot(&app);
    dispatch(&mut app, &opened, "reset_gallery");
    assert_eq!(
        snapshot(&app)
            .pointer("/createSurface/dataModel/gallery/modalOpenings")
            .and_then(Value::as_u64),
        Some(0)
    );

    let reset = snapshot(&app);
    dispatch(&mut app, &reset, "show_todo");
    let returned = snapshot(&app);
    assert!(
        returned
            .pointer("/createSurface/dataModel/gallery")
            .is_some_and(Value::is_object)
    );
    assert_eq!(
        returned.pointer("/createSurface/dataModel/galleryVisible"),
        Some(&Value::Bool(false))
    );
    assert!(find_event(&returned, "show_gallery").is_some());
}

fn dispatch(app: &mut Application<TodoApp>, surface: &Value, name: &str) {
    let source_component_id =
        find_event(surface, name).unwrap_or_else(|| panic!("snapshot must contain event {name}"));
    let updates = block_on(app.handle(action(source_component_id, name, json!({}))))
        .unwrap_or_else(|error| panic!("{name} must succeed: {error}"));
    assert!(
        updates
            .iter()
            .all(|message| { !matches!(message, AgentToRendererMessage::UpdateComponents(_)) })
    );
    assert_eq!(
        surface["createSurface"]["components"],
        snapshot(app)["createSurface"]["components"]
    );
}

fn snapshot(app: &Application<TodoApp>) -> Value {
    serde_json::to_value(
        app.snapshot()
            .expect("started application must have a snapshot"),
    )
    .expect("application snapshot must serialize")
}

fn find_event<'a>(surface: &'a Value, name: &str) -> Option<&'a str> {
    surface["createSurface"]["components"]
        .as_array()?
        .iter()
        .find(|component| {
            component
                .pointer("/action/event/name")
                .and_then(Value::as_str)
                == Some(name)
        })
        .and_then(|component| component["id"].as_str())
}

fn collect_values_for_key(value: &Value, key: &str, output: &mut BTreeSet<String>) {
    match value {
        Value::Object(object) => {
            for (name, child) in object {
                if name == key
                    && let Some(value) = child.as_str()
                {
                    output.insert(value.to_owned());
                }
                collect_values_for_key(child, key, output);
            }
        }
        Value::Array(array) => {
            for child in array {
                collect_values_for_key(child, key, output);
            }
        }
        _ => {}
    }
}

fn collect_format_string_paths(value: &Value, paths: &mut BTreeSet<String>) {
    match value {
        Value::Object(object) => {
            if object.get("@call").and_then(Value::as_str) == Some("formatString")
                && let Some(template) = object
                    .get("args")
                    .and_then(|args| args.get("value"))
                    .and_then(Value::as_str)
            {
                for segment in template.split("${/").skip(1) {
                    if let Some((path, _)) = segment.split_once('}') {
                        paths.insert(format!("/{path}"));
                    }
                }
            }
            for child in object.values() {
                collect_format_string_paths(child, paths);
            }
        }
        Value::Array(array) => {
            for child in array {
                collect_format_string_paths(child, paths);
            }
        }
        _ => {}
    }
}

fn collect_arrays_for_key<'a>(value: &'a Value, key: &str, output: &mut Vec<&'a [Value]>) {
    match value {
        Value::Object(object) => {
            for (name, child) in object {
                if name == key
                    && let Some(array) = child.as_array()
                {
                    output.push(array);
                }
                collect_arrays_for_key(child, key, output);
            }
        }
        Value::Array(array) => {
            for child in array {
                collect_arrays_for_key(child, key, output);
            }
        }
        _ => {}
    }
}

fn action(source_component_id: &str, name: &str, context: Value) -> ActionMessage {
    ActionMessage {
        version: ProtocolVersion::V1_0,
        action: ActionEvent {
            name: name.to_owned(),
            user_message: None,
            surface_id: SURFACE_ID.to_owned(),
            source_component_id: source_component_id.to_owned(),
            timestamp: "2026-11-28T00:00:00Z".to_owned(),
            context: match context {
                Value::Object(context) => context,
                _ => Map::new(),
            },
            metadata: None,
        },
    }
}
