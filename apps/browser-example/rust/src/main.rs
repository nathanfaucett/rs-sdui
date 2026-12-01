use a2ui::{ActionEvent, ActionMessage, ProtocolVersion};
use futures::executor::block_on;
use sdui_browser_example::application;
use serde_json::{Map, Value, json};

const SURFACE_ID: &str = "main";

fn main() {
    block_on(async {
        let (mut app, mut messages) = application()
            .mount(SURFACE_ID)
            .expect("initial view must be valid");
        let surface = serde_json::to_value(&messages[0]).expect("initial surface must serialize");
        for (name, context) in [
            ("add_todo", json!({"title": "Learn A2UI"})),
            ("add_todo", json!({"title": "Build a todo list"})),
            ("toggle", json!({"id": 1})),
            ("save", json!({"id": 2, "title": "Ship the todo list"})),
            ("show_active", json!({})),
        ] {
            let source_component_id = find_event(&surface, name)
                .unwrap_or_else(|| panic!("snapshot must contain event {name}"));
            messages.extend(
                app.handle(action(source_component_id, name, context))
                    .await
                    .unwrap_or_else(|error| panic!("{name} must succeed: {error}")),
            );
        }
        let json = serde_json::to_string(&messages).expect("A2UI messages must serialize");
        println!("{json}");
    });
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

fn action(source_component_id: &str, name: &str, context: Value) -> ActionMessage {
    ActionMessage {
        version: ProtocolVersion::V1_0,
        action: ActionEvent {
            name: name.to_owned(),
            user_message: None,
            surface_id: SURFACE_ID.to_owned(),
            source_component_id: source_component_id.to_owned(),
            timestamp: "2026-11-22T00:00:00Z".to_owned(),
            context: match context {
                Value::Object(context) => context,
                _ => Map::new(),
            },
            metadata: None,
        },
    }
}
