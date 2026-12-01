use std::{collections::BTreeMap, io};

use a2ui::{
    ActionEvent, ActionMessage, AgentToRendererMessage, DataBinding, Event, ProtocolVersion,
};
use futures::{
    executor::block_on,
    io::{AsyncReadExt, Cursor},
};
use sdui::{
    A2uiData, Application, ApplicationError, Effect, Element, EventExt, MountedApplication,
    Template,
};
use serde::{
    Serialize, Serializer,
    ser::{Error as _, SerializeStruct},
};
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

fn counter_view() -> Element {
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
    Application::new(CATALOG_ID, Counter::default(), counter_view)
}

fn mounted_counter() -> MountedApplication<Counter> {
    let (app, _) = counter().mount("main").unwrap();
    app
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
        let (mut app, messages) = Application::new(CATALOG_ID, initial, || {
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
        })
        .mount("main")
        .unwrap();

        let initial = serde_json::to_value(messages).unwrap();
        assert_eq!(
            initial[0]["createSurface"]["components"],
            json!([
                {
                    "id": "root",
                    "component": "Column",
                    "children": {"componentId": "root_i0", "path": "/items"}
                },
                {
                    "id": "root_i0",
                    "component": "Button",
                    "child": "root_i0_k5_child",
                    "action": {
                        "event": {
                            "name": "clear",
                            "context": {"id": {"@path": "id"}}
                        }
                    }
                },
                {
                    "id": "root_i0_k5_child",
                    "component": "Text",
                    "text": {"@path": "label"}
                }
            ])
        );

        let updates = app
            .handle(action("root_i0", "clear", "main"))
            .await
            .unwrap();
        assert_eq!(updates, Vec::new());
    });
}

#[test]
fn components_render_state_and_actions() {
    block_on(async {
        let mut app = mounted_counter();
        let updates = app
            .handle(action("root_i1", "increment", "main"))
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
            app.handle(action("root_i1", "increment", "other"))
                .await
                .unwrap_err(),
            ApplicationError::UnexpectedSurface {
                expected: "main".to_owned(),
                actual: "other".to_owned(),
            }
        );

        // A no-op still repairs input changes made only inside the renderer.
        let updates = app.handle(action("root_i2", "noop", "main")).await.unwrap();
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
        let (mut app, messages) = Application::new(CATALOG_ID, Counter::default(), || {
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
        })
        .mount("main")
        .unwrap();
        let initial = serde_json::to_value(messages).unwrap();
        assert_eq!(
            initial[0]["createSurface"]["components"][0]["children"],
            json!(["root_i0", "root_i1"])
        );
        assert_eq!(
            initial[0]["createSurface"]["components"][1]["action"],
            json!({"event": {"name": "select"}})
        );
        assert_eq!(
            initial[0]["createSurface"]["components"][3]["action"],
            json!({"event": {"name": "select"}})
        );

        app.handle(action("root_i0", "select", "main"))
            .await
            .unwrap();
        assert_eq!(app.state().count, 1);
        app.handle(action("root_i1", "select", "main"))
            .await
            .unwrap();
        assert_eq!(app.state().count, 2);
        app.handle(action("root", "select", "main"))
            .await
            .expect_err("a matching name from the wrong component must fail");
        assert_eq!(app.state().count, 2);
    });
}

#[derive(A2uiData, Serialize)]
struct Detail {
    detail_hidden: bool,
}

fn detail() -> Application<Detail> {
    Application::new(
        CATALOG_ID,
        Detail {
            detail_hidden: false,
        },
        || {
            column((
                text("Detail").property(
                    "@accessibility",
                    json!({"hidden": Detail::paths().detail_hidden()}),
                ),
                button(
                    text("Hide detail"),
                    Event::new("hide").on(|_: &Detail, _| Detail {
                        detail_hidden: true,
                    }),
                ),
            ))
        },
    )
}

#[test]
fn visibility_changes_emit_only_data_and_keep_snapshot_components_fixed() {
    block_on(async {
        let (mut app, messages) = detail().mount("main").unwrap();
        let initial = serde_json::to_value(&messages[0]).unwrap();
        let updates = app.handle(action("root_i1", "hide", "main")).await.unwrap();
        assert_eq!(updates.len(), 1);
        assert!(matches!(
            &updates[0],
            AgentToRendererMessage::UpdateDataModel(message)
                if message.update_data_model.path.as_deref() == Some("/detail_hidden")
        ));

        let snapshot = serde_json::to_value(app.snapshot()).unwrap();
        assert_eq!(
            snapshot["createSurface"]["components"],
            initial["createSurface"]["components"]
        );
        assert_eq!(
            snapshot["createSurface"]["dataModel"],
            json!({"detail_hidden": true})
        );
    });
}

#[test]
fn async_effects_apply_io_results_and_failed_effects_roll_back() {
    block_on(async {
        let input = Cursor::new(b"42".to_vec());
        let (mut app, _) = Application::new(CATALOG_ID, Counter::default(), move || {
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
                button(
                    text("Fail"),
                    Event::new("fail").on_effect(|_, _| {
                        Effect::<Counter>::new(async {
                            Err(io::Error::other("injected effect failure").into())
                        })
                    }),
                ),
            ))
        })
        .mount("main")
        .unwrap();

        assert_send(app.handle(action("root_i1", "load", "main")))
            .await
            .unwrap();
        assert_eq!(app.state().count, 42);
        let components = serde_json::to_value(app.snapshot()).unwrap();
        app.handle(action("root_i2", "fail", "main"))
            .await
            .unwrap_err();
        assert_eq!(app.state().count, 42);
        assert_eq!(
            serde_json::to_value(app.snapshot()).unwrap()["createSurface"]["components"],
            components["createSurface"]["components"]
        );
    });
}

#[derive(Debug)]
struct FallibleState {
    value: i32,
    fail_serialization: bool,
}

impl Serialize for FallibleState {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.fail_serialization {
            return Err(S::Error::custom("injected serialization failure"));
        }
        let mut state = serializer.serialize_struct("FallibleState", 1)?;
        state.serialize_field("value", &self.value)?;
        state.end()
    }
}

#[test]
fn action_and_next_state_failures_preserve_fixed_runtime_behavior() {
    block_on(async {
        let initial = FallibleState {
            value: 0,
            fail_serialization: false,
        };
        let (mut app, _) = Application::new(CATALOG_ID, initial, || {
            column((
                button(
                    text("Action failure"),
                    Event::new("action_failure").on(
                        |_: &FallibleState, _| -> Result<FallibleState, sdui::BoxError> {
                            Err("injected action failure".into())
                        },
                    ),
                ),
                button(
                    text("Serialization failure"),
                    Event::new("serialization_failure").on(|_: &FallibleState, _| FallibleState {
                        value: 99,
                        fail_serialization: true,
                    }),
                ),
                button(
                    text("Increment"),
                    Event::new("increment").on(|state: &FallibleState, _| FallibleState {
                        value: state.value + 1,
                        fail_serialization: false,
                    }),
                ),
            ))
        })
        .mount("main")
        .unwrap();
        let initial = serde_json::to_value(app.snapshot()).unwrap();

        app.handle(action("root_i0", "action_failure", "main"))
            .await
            .unwrap_err();
        assert_eq!(app.state().value, 0);
        app.handle(action("root_i1", "serialization_failure", "main"))
            .await
            .unwrap_err();
        assert_eq!(app.state().value, 0);
        assert!(!app.state().fail_serialization);
        assert_eq!(serde_json::to_value(app.snapshot()).unwrap(), initial);

        app.handle(action("root_i2", "increment", "main"))
            .await
            .unwrap();
        assert_eq!(app.state().value, 1);
    });
}

#[test]
fn key_removal_replaces_the_smallest_parent_object() {
    block_on(async {
        let initial = MapState {
            profile: BTreeMap::from([("age".to_owned(), 1), ("name".to_owned(), 2)]),
        };
        let (mut app, _) = Application::new(CATALOG_ID, initial, || {
            button(
                text("Remove age"),
                Event::new("remove").on(|state: &MapState, _| {
                    let mut profile = state.profile.clone();
                    profile.remove("age");
                    MapState { profile }
                }),
            )
        })
        .mount("main")
        .unwrap();
        let updates = app.handle(action("root", "remove", "main")).await.unwrap();
        assert_eq!(updates.len(), 1);
        assert!(matches!(
            &updates[0],
            AgentToRendererMessage::UpdateDataModel(message)
                if message.update_data_model.path.as_deref() == Some("/profile")
                    && message.update_data_model.value == json!({"name": 2})
        ));
    });
}

#[derive(Serialize)]
struct MapState {
    profile: BTreeMap<String, i32>,
}

#[test]
fn unchanged_unbound_state_emits_no_messages() {
    block_on(async {
        let (mut app, _) = Application::new(CATALOG_ID, Counter::default(), || {
            button(
                text("Noop"),
                Event::new("noop").on(|state: &Counter, _| Counter { count: state.count }),
            )
        })
        .mount("main")
        .unwrap();
        let updates = app.handle(action("root", "noop", "main")).await.unwrap();
        assert_eq!(updates, Vec::new());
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
