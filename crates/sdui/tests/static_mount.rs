use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use a2ui::{ActionEvent, ActionMessage, Component, DynamicString, Event, ProtocolVersion};
use futures::executor::block_on;
use sdui::{A2uiData, Application, ApplicationError, Element, EventExt, IntoChildren, ViewAction};
use serde::Serialize;
use serde_json::{Map, json};

const CATALOG_ID: &str = "test:catalog";

#[derive(A2uiData, Debug, Default, Serialize)]
struct Counter {
    count: i32,
}

fn counter_view() -> Element {
    column((
        text(Counter::paths().count()),
        button(
            text("Increment"),
            Event::new("increment").on(|state: &Counter, _| Counter {
                count: state.count + 1,
            }),
        ),
    ))
}

#[test]
fn mount_uses_caller_identity_and_materializes_the_template_once() {
    let evaluations = Arc::new(AtomicUsize::new(0));
    let template_evaluations = Arc::clone(&evaluations);
    let (app, messages) = Application::new(CATALOG_ID, Counter::default(), move || {
        template_evaluations.fetch_add(1, Ordering::SeqCst);
        counter_view()
    })
    .mount("mounted.counter")
    .unwrap();

    assert_eq!(app.state().count, 0);
    assert_eq!(evaluations.load(Ordering::SeqCst), 1);
    assert_eq!(
        serde_json::to_value(messages).unwrap(),
        json!([{
            "version": "1.0",
            "createSurface": {
                "surfaceId": "mounted.counter",
                "catalogId": CATALOG_ID,
                "components": [
                    {
                        "id": "root",
                        "component": "Column",
                        "children": ["root_i0", "root_i1"]
                    },
                    {
                        "id": "root_i0",
                        "component": "Text",
                        "text": {"@path": "/count"}
                    },
                    {
                        "id": "root_i1",
                        "component": "Button",
                        "child": "root_i1_k5_child",
                        "action": {"event": {"name": "increment"}}
                    },
                    {"id": "root_i1_k5_child", "component": "Text", "text": "Increment"}
                ],
                "dataModel": {"count": 0}
            }
        }])
    );
}

#[test]
fn actions_execute_fixed_callbacks_without_reevaluating_the_template() {
    block_on(async {
        let evaluations = Arc::new(AtomicUsize::new(0));
        let template_evaluations = Arc::clone(&evaluations);
        let (mut app, _) = Application::new(CATALOG_ID, Counter::default(), move || {
            template_evaluations.fetch_add(1, Ordering::SeqCst);
            counter_view()
        })
        .mount("mounted.counter")
        .unwrap();

        let updates = app
            .handle(action("root_i1", "increment", "mounted.counter"))
            .await
            .unwrap();
        assert_eq!(app.state().count, 1);
        assert_eq!(
            serde_json::to_value(updates).unwrap(),
            json!([{
                "version": "1.0",
                "updateDataModel": {
                    "surfaceId": "mounted.counter",
                    "path": "/count",
                    "value": 1
                }
            }])
        );

        app.handle(action("root_i1", "missing", "mounted.counter"))
            .await
            .unwrap_err();
        assert_eq!(app.state().count, 1);
        assert_eq!(
            app.handle(action("root_i1", "increment", "other"))
                .await
                .unwrap_err(),
            ApplicationError::UnexpectedSurface {
                expected: "mounted.counter".to_owned(),
                actual: "other".to_owned(),
            }
        );
        assert_eq!(app.state().count, 1);
        assert_eq!(evaluations.load(Ordering::SeqCst), 1);
    });
}

#[test]
fn snapshots_reuse_fixed_components_with_current_data() {
    block_on(async {
        let evaluations = Arc::new(AtomicUsize::new(0));
        let template_evaluations = Arc::clone(&evaluations);
        let (mut app, messages) = Application::new(CATALOG_ID, Counter::default(), move || {
            template_evaluations.fetch_add(1, Ordering::SeqCst);
            counter_view()
        })
        .mount("mounted.counter")
        .unwrap();
        let initial = messages.into_iter().next().unwrap();
        assert_eq!(app.snapshot(), initial);

        app.handle(action("root_i1", "increment", "mounted.counter"))
            .await
            .unwrap();
        let initial = serde_json::to_value(initial).unwrap();
        let snapshot = serde_json::to_value(app.snapshot()).unwrap();
        assert_eq!(
            snapshot["createSurface"]["components"],
            initial["createSurface"]["components"]
        );
        assert_eq!(snapshot["createSurface"]["dataModel"], json!({"count": 1}));
        assert_eq!(evaluations.load(Ordering::SeqCst), 1);
    });
}

#[test]
fn close_uses_mount_identity_and_a_fresh_mount_materializes_once_again() {
    let evaluations = Arc::new(AtomicUsize::new(0));
    let first_evaluations = Arc::clone(&evaluations);
    let (first, first_messages) = Application::new(CATALOG_ID, Counter::default(), move || {
        first_evaluations.fetch_add(1, Ordering::SeqCst);
        counter_view()
    })
    .mount("first.surface")
    .unwrap();
    let first_surface = serde_json::to_value(first_messages).unwrap();
    assert_eq!(evaluations.load(Ordering::SeqCst), 1);
    assert_eq!(
        serde_json::to_value(first.close()).unwrap(),
        json!([{
            "version": "1.0",
            "deleteSurface": {"surfaceId": "first.surface"}
        }])
    );
    assert_eq!(evaluations.load(Ordering::SeqCst), 1);

    let second_evaluations = Arc::clone(&evaluations);
    let (_second, second_messages) = Application::new(CATALOG_ID, Counter::default(), move || {
        second_evaluations.fetch_add(1, Ordering::SeqCst);
        counter_view()
    })
    .mount("second.surface")
    .unwrap();
    let second_surface = serde_json::to_value(second_messages).unwrap();
    assert_eq!(evaluations.load(Ordering::SeqCst), 2);
    assert_eq!(
        second_surface[0]["createSurface"]["surfaceId"],
        "second.surface"
    );
    assert_eq!(
        second_surface[0]["createSurface"]["components"],
        first_surface[0]["createSurface"]["components"]
    );
}

#[test]
fn nested_template_functions_also_run_only_during_mount() {
    block_on(async {
        let root_evaluations = Arc::new(AtomicUsize::new(0));
        let nested_evaluations = Arc::new(AtomicUsize::new(0));
        let root_counts = Arc::clone(&root_evaluations);
        let nested_counts = Arc::clone(&nested_evaluations);
        let (mut app, _) = Application::new(CATALOG_ID, Counter::default(), move || {
            root_counts.fetch_add(1, Ordering::SeqCst);
            let nested_counts = Arc::clone(&nested_counts);
            let nested = move || {
                nested_counts.fetch_add(1, Ordering::SeqCst);
                text("Nested")
            };
            column((
                nested(),
                button(
                    text("Increment"),
                    Event::new("increment").on(|state: &Counter, _| Counter {
                        count: state.count + 1,
                    }),
                ),
            ))
        })
        .mount("main")
        .unwrap();

        app.handle(action("root_i1", "increment", "main"))
            .await
            .unwrap();
        app.handle(action("root_i1", "unknown", "main"))
            .await
            .unwrap_err();
        let _ = app.state();
        let _ = app.snapshot();
        let _ = app.close();
        assert_eq!(root_evaluations.load(Ordering::SeqCst), 1);
        assert_eq!(nested_evaluations.load(Ordering::SeqCst), 1);
    });
}

#[test]
fn generated_ids_are_uax31_and_unambiguous_for_underscore_keys() {
    let (_app, messages) = Application::new(CATALOG_ID, Counter::default(), || {
        Element::new(Component::new("", "Column"))
            .child("a_", column(text("Indexed")))
            .child(
                "a",
                Element::new(Component::new("", "Column")).child("_0", text("Keyed")),
            )
    })
    .mount("main")
    .unwrap();

    let messages = serde_json::to_value(messages).unwrap();
    let ids = messages[0]["createSurface"]["components"]
        .as_array()
        .unwrap()
        .iter()
        .map(|component| component["id"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        ids,
        [
            "root",
            "root_k2_a_",
            "root_k2_a__i0",
            "root_k1_a",
            "root_k1_a_k2__0",
        ]
    );
}

#[derive(Debug, Serialize)]
struct OtherState {
    value: i32,
}

#[test]
fn mount_rejects_a_callback_for_another_state_type() {
    let error = Application::new(CATALOG_ID, Counter::default(), || {
        button(
            text("Invalid"),
            Event::new("invalid").on(|_: &OtherState, _| OtherState { value: 1 }),
        )
    })
    .mount("main")
    .unwrap_err();
    assert!(matches!(
        error,
        ApplicationError::InvalidView(message)
            if message.contains("handler for another state type")
    ));
}

#[test]
fn mount_rejects_duplicate_handlers_before_publishing_a_surface() {
    let error = Application::new(CATALOG_ID, Counter::default(), || {
        button(text("Duplicate"), Event::new("duplicate"))
            .action(
                "firstAction",
                Event::new("duplicate").on(|state: &Counter, _| Counter {
                    count: state.count + 1,
                }),
            )
            .action(
                "secondAction",
                Event::new("duplicate").on(|state: &Counter, _| Counter {
                    count: state.count + 2,
                }),
            )
    })
    .mount("main")
    .unwrap_err();
    assert!(matches!(
        error,
        ApplicationError::InvalidView(message) if message.contains("duplicate handlers")
    ));
}

#[test]
fn mount_rejects_invalid_templates_and_initial_state() {
    let template_error = Application::new(CATALOG_ID, Counter::default(), || {
        Element::new(Component::new("", "Not a component"))
    })
    .mount("main")
    .unwrap_err();
    assert!(matches!(template_error, ApplicationError::InvalidView(_)));

    let state_error = Application::new(CATALOG_ID, 1, || text("Invalid state"))
        .mount("main")
        .unwrap_err();
    assert!(matches!(state_error, ApplicationError::InvalidState(_)));
}

fn action(source_component_id: &str, name: &str, surface_id: &str) -> ActionMessage {
    ActionMessage {
        version: ProtocolVersion::V1_0,
        action: ActionEvent {
            name: name.to_owned(),
            user_message: None,
            surface_id: surface_id.to_owned(),
            source_component_id: source_component_id.to_owned(),
            timestamp: "2026-11-30T00:00:00Z".to_owned(),
            context: Map::new(),
            metadata: None,
        },
    }
}

fn text(value: impl Into<DynamicString>) -> Element {
    let value: DynamicString = value.into();
    Element::new(Component::new("", "Text")).property("text", value)
}

fn button(child: impl Into<Element>, action: impl Into<ViewAction>) -> Element {
    Element::new(Component::new("", "Button"))
        .child("child", child)
        .action("action", action)
}

fn column(children: impl IntoChildren) -> Element {
    Element::new(Component::new("", "Column")).children("children", children)
}
