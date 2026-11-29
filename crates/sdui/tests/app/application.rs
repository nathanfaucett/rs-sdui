use std::iter::once;

use a2ui::{
    ActionEvent, ActionMessage, AgentToRendererMessage, DataBinding, Event, ProtocolVersion,
};
use futures::{
    executor::block_on,
    io::{AsyncReadExt, Cursor},
};
use sdui::A2uiData;
use sdui::{Application, ApplicationError};
use sdui::{Effect, Element, EventExt, Template};
use serde::Serialize;
use serde_json::{Map, json};

use crate::support::{CATALOG_ID, button, column, text};

#[derive(A2uiData, Clone, Debug, Default, Serialize)]
struct Counter {
    count: i32,
}

/// A reusable component: typed props in, a declarative view out.
fn counter_label() -> impl Into<Element> + 'static {
    text(Counter::paths().count())
}

fn counter_view(_state: &Counter) -> Element {
    column((
        counter_label(),
        button(
            text("Increment"),
            Event::new("increment").on(|state: &Counter, _| Counter {
                count: state.count + 1,
            }),
        ),
        button(
            text("Noop"),
            Event::new("noop").on(|state: &Counter, _| Counter { count: state.count }),
        ),
    ))
}

fn counter() -> Application<Counter> {
    Application::new("main", CATALOG_ID, Counter::default(), counter_view)
}

#[test]
fn complete_tree_serializes_as_standard_a2ui_json() {
    let messages = counter().start().unwrap();
    assert_eq!(
        serde_json::to_value(messages).unwrap(),
        json!([{
            "version": "1.0",
            "createSurface": {
                "surfaceId": "main",
                "catalogId": CATALOG_ID,
                "components": [
                    {
                        "id": "root",
                        "component": "Column",
                        "children": ["root_0", "root_1", "root_2"]
                    },
                    {
                        "id": "root_0",
                        "component": "Text",
                        "text": {"@path": "/count"}
                    },
                    {
                        "id": "root_1",
                        "component": "Button",
                        "child": "root_1_0",
                        "action": {"event": {"name": "increment"}}
                    },
                    {"id": "root_1_0", "component": "Text", "text": "Increment"},
                    {
                        "id": "root_2",
                        "component": "Button",
                        "child": "root_2_0",
                        "action": {"event": {"name": "noop"}}
                    },
                    {"id": "root_2_0", "component": "Text", "text": "Noop"}
                ],
                "dataModel": {"count": 0}
            }
        }])
    );
}

#[derive(A2uiData, Clone, Debug, Default, Serialize)]
struct ListState {
    items: Vec<ListItem>,
}

#[derive(A2uiData, Clone, Debug, Serialize)]
struct ListItem {
    id: u64,
    label: String,
}

#[test]
fn template_children_emit_standard_references_and_keep_handlers() {
    block_on(async {
        let initial = ListState {
            items: vec![ListItem {
                id: 7,
                label: "First".to_owned(),
            }],
        };
        let mut app = Application::new("main", CATALOG_ID, initial, |_| {
            column(Template::new(
                ListState::paths().items(),
                button(
                    text(DataBinding::new("label")),
                    Event::new("clear")
                        .context("id", DataBinding::new("id"))
                        .on(|state: &ListState, _| ListState {
                            items: state.items.clone(),
                        }),
                ),
            ))
        });

        let start = serde_json::to_value(app.start().unwrap()).unwrap();
        assert_eq!(
            start[0]["createSurface"]["components"],
            json!([
                {
                    "id": "root",
                    "component": "Column",
                    "children": {"componentId": "root_0", "path": "/items"}
                },
                {
                    "id": "root_0",
                    "component": "Button",
                    "child": "root_0_0",
                    "action": {
                        "event": {
                            "name": "clear",
                            "context": {"id": {"@path": "id"}}
                        }
                    }
                },
                {
                    "id": "root_0_0",
                    "component": "Text",
                    "text": {"@path": "label"}
                }
            ])
        );

        app.handle(action("root_0", "clear", "main")).await.unwrap();
    });
}

#[test]
fn snapshot_at_start_equals_start_message() {
    let mut app = counter();
    let start = app.start().unwrap().into_iter().next().unwrap();
    assert_eq!(app.snapshot(), Ok(start));
}

#[test]
fn components_render_state_and_actions() {
    block_on(async {
        let mut app = counter();
        assert!(matches!(
            app.start().as_deref(),
            Ok([AgentToRendererMessage::CreateSurface(_)])
        ));

        let updates = app
            .handle(action("root_1", "increment", "main"))
            .await
            .unwrap();
        assert_eq!(app.state().count, 1);
        assert_eq!(updates.len(), 1);
        assert!(matches!(
            &updates[0],
            AgentToRendererMessage::UpdateDataModel(message)
                if message.update_data_model.path.as_deref() == Some("/count")
                    && message.update_data_model.value == json!(1)
        ));

        app.handle(action("root", "unknown", "main"))
            .await
            .unwrap_err();
        assert_eq!(app.state().count, 1);
        assert_eq!(
            app.handle(action("root_1", "increment", "other"))
                .await
                .unwrap_err(),
            ApplicationError::UnexpectedSurface {
                expected: "main".to_owned(),
                actual: "other".to_owned(),
            }
        );

        // A no-op still repairs input changes made only inside the renderer.
        let updates = app.handle(action("root_2", "noop", "main")).await.unwrap();
        assert_eq!(updates.len(), 1);
        assert!(matches!(
            &updates[0],
            AgentToRendererMessage::UpdateDataModel(message)
                if message.update_data_model.path.as_deref() == Some("/count")
                    && message.update_data_model.value == json!(1)
        ));
    });
}

#[test]
fn event_names_are_scoped_by_surface_and_source_component() {
    block_on(async {
        let mut app = Application::new("main", CATALOG_ID, Counter::default(), |_| {
            column((
                button(
                    text("First"),
                    Event::new("select").on(|_: &Counter, _| Counter { count: 1 }),
                ),
                button(
                    text("Second"),
                    Event::new("select").on(|_: &Counter, _| Counter { count: 2 }),
                ),
            ))
        });
        let initial = serde_json::to_value(app.start().unwrap()).unwrap();
        assert_eq!(
            initial[0]["createSurface"]["components"][0]["children"],
            json!(["root_0", "root_1"])
        );
        assert_eq!(
            initial[0]["createSurface"]["components"][1]["action"],
            json!({"event": {"name": "select"}})
        );
        assert_eq!(
            initial[0]["createSurface"]["components"][3]["action"],
            json!({"event": {"name": "select"}})
        );

        app.handle(action("root_0", "select", "main"))
            .await
            .unwrap();
        assert_eq!(app.state().count, 1);
        app.handle(action("root_1", "select", "main"))
            .await
            .unwrap();
        assert_eq!(app.state().count, 2);
        app.handle(action("root", "select", "main"))
            .await
            .expect_err("a matching name from the wrong component must fail");
        assert_eq!(app.state().count, 2);
    });
}

#[derive(Clone, Serialize)]
struct Detail {
    show_detail: bool,
}

fn detail() -> Application<Detail> {
    Application::new(
        "main",
        CATALOG_ID,
        Detail { show_detail: true },
        |state: &Detail| {
            let children = once(text("1"))
                .chain(state.show_detail.then(|| text("Detail")))
                .collect::<Vec<_>>();
            column((
                column(children),
                button(
                    text("Hide detail"),
                    Event::new("hide").on(|_: &Detail, _| Detail { show_detail: false }),
                ),
            ))
        },
    )
}

#[test]
fn snapshot_after_an_action_contains_current_state_and_components() {
    block_on(async {
        let mut app = detail();
        app.start().unwrap();
        app.handle(action("root_1", "hide", "main")).await.unwrap();

        let AgentToRendererMessage::CreateSurface(message) = app.snapshot().unwrap() else {
            panic!("snapshot must contain createSurface");
        };
        let surface = message.create_surface;
        assert_eq!(
            serde_json::to_value(surface.data_model).unwrap(),
            json!({"show_detail": false})
        );
        let components = serde_json::to_value(surface.components).unwrap();
        let components = components.as_array().unwrap();
        assert_eq!(components.len(), 5);
        assert!(components.iter().any(|component| {
            component["id"] == "root_0" && component["children"] == json!(["root_0_0"])
        }));
        assert!(
            !components
                .iter()
                .any(|component| component["text"] == "Detail")
        );
    });
}

#[test]
fn conditional_children_do_not_recreate_the_surface() {
    block_on(async {
        let mut app = detail();
        app.start().unwrap();

        let updates = app.handle(action("root_1", "hide", "main")).await.unwrap();
        assert!(matches!(
            &updates[1],
            AgentToRendererMessage::UpdateComponents(message)
                if message.update_components.components.len() == 1
                    && message.update_components.components[0].id() == Some("root_0")
        ));
        assert!(
            !updates
                .iter()
                .any(|message| matches!(message, AgentToRendererMessage::DeleteSurface(_)))
        );
    });
}

#[test]
fn async_effects_apply_io_results_to_state() {
    block_on(async {
        let input = Cursor::new(b"42".to_vec());
        let mut app = Application::new(
            "main",
            CATALOG_ID,
            Counter::default(),
            move |_state: &Counter| {
                let input = input.clone();
                column((
                    counter_label(),
                    button(
                        text("Load"),
                        Event::new("load").on_effect(move |_, _| {
                            let mut input = input.clone();
                            Effect::new(async move {
                                let mut value = String::new();
                                input.read_to_string(&mut value).await?;
                                let count = value.parse()?;
                                Ok(Counter { count })
                            })
                        }),
                    ),
                ))
            },
        );
        app.start().unwrap();

        assert_send(app.handle(action("root_1", "load", "main")))
            .await
            .unwrap();
        assert_eq!(app.state().count, 42);
    });
}

#[test]
fn snapshot_after_close_returns_not_started() {
    let mut app = counter();
    app.start().unwrap();
    app.close().unwrap();
    assert_eq!(app.snapshot().unwrap_err(), ApplicationError::NotStarted);
}

#[test]
fn close_allows_a_clean_restart() {
    block_on(async {
        let mut app = counter();
        app.start().unwrap();
        app.handle(action("root_1", "increment", "main"))
            .await
            .unwrap();
        assert!(matches!(
            app.close().as_deref(),
            Ok([AgentToRendererMessage::DeleteSurface(_)])
        ));
        assert_eq!(
            app.handle(action("root_2", "noop", "main"))
                .await
                .unwrap_err(),
            ApplicationError::NotStarted
        );
        app.start().unwrap();
        assert_eq!(app.start().unwrap_err(), ApplicationError::AlreadyStarted);
    });
}

#[cfg(not(target_arch = "wasm32"))]
const fn assert_send<T: Send>(value: T) -> T {
    value
}

#[cfg(target_arch = "wasm32")]
const fn assert_send<T>(value: T) -> T {
    value
}

fn action(source_component_id: &str, name: &str, surface_id: &str) -> ActionMessage {
    ActionMessage {
        version: ProtocolVersion::V1_0,
        action: ActionEvent {
            name: name.to_owned(),
            user_message: None,
            surface_id: surface_id.to_owned(),
            source_component_id: source_component_id.to_owned(),
            timestamp: "2026-11-22T00:00:00Z".to_owned(),
            context: Map::new(),
            metadata: None,
        },
    }
}
