use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use a2ui::{
    AgentToRendererMessage, CallAgentFunction, CallAgentFunctionMessage, Component, DynamicString,
    FunctionCall, FunctionResult, ProtocolVersion, RendererToAgentMessage,
};
use futures::executor::block_on;
use sdui::{
    A2uiData, Action, Application, ApplicationError, Element, IntoChildren, MaybeSend, MaybeSync,
    function::CatalogSet,
};
use serde::Serialize;
use serde_json::json;

const CATALOG_ID: &str = "test:catalog";

#[allow(
    dead_code,
    reason = "generated catalogs include helpers unused by this test"
)]
mod generated {
    include!(concat!(env!("OUT_DIR"), "/a2ui_catalogs.rs"));
}
use generated::commands;

#[derive(A2uiData, Debug, Default, Serialize)]
struct Counter {
    count: i64,
}

fn counter_view() -> Element {
    column((
        text(Counter::paths().count()),
        button(text("Increment"), commands::functions::increment(1)),
    ))
}

fn counter_application(
    view: impl Fn() -> Element + MaybeSend + MaybeSync + 'static,
) -> Application<Counter> {
    let catalogs =
        CatalogSet::from_json(include_str!("app/command_catalog.json")).expect("command catalog");
    let mut application =
        Application::new(CATALOG_ID, Counter::default(), view).with_catalogs(catalogs);
    commands::functions::IncrementFunction::register(
        &mut application,
        |state: &Counter, args: commands::functions::IncrementArgs| Counter {
            count: state.count + args.amount,
        },
    )
    .expect("increment registration");
    application
}

#[test]
fn mount_uses_caller_identity_and_materializes_the_template_once() {
    let evaluations = Arc::new(AtomicUsize::new(0));
    let template_evaluations = Arc::clone(&evaluations);
    let (app, messages) = counter_application(move || {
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
                        "action": {
                            "functionCall": {
                                "@call": "increment",
                                "catalogId": CATALOG_ID,
                                "args": {"amount": 1}
                            }
                        }
                    },
                    {"id": "root_i1_k5_child", "component": "Text", "text": "Increment"}
                ],
                "dataModel": {"count": 0}
            }
        }])
    );
}

#[test]
fn commands_execute_without_reevaluating_the_template() {
    block_on(async {
        let evaluations = Arc::new(AtomicUsize::new(0));
        let template_evaluations = Arc::clone(&evaluations);
        let (mut app, _) = counter_application(move || {
            template_evaluations.fetch_add(1, Ordering::SeqCst);
            counter_view()
        })
        .mount("mounted.counter")
        .unwrap();

        let messages = app
            .handle_message(command("mounted.counter", "increment", "increment"))
            .await
            .unwrap();
        assert_eq!(app.state().count, 1);
        assert_eq!(messages.len(), 2);
        assert_eq!(
            serde_json::to_value(&messages[0]).unwrap(),
            json!({
                "version": "1.0",
                "updateDataModel": {
                    "surfaceId": "mounted.counter",
                    "path": "/count",
                    "value": 1
                }
            })
        );

        let messages = app
            .handle_message(command("mounted.counter", "missing", "missing"))
            .await
            .unwrap();
        assert_error(&messages, "UNKNOWN_FUNCTION");
        assert_eq!(app.state().count, 1);
        let messages = app
            .handle_message(command("other", "wrong-surface", "increment"))
            .await
            .unwrap();
        assert_error(&messages, "INVALID_FUNCTION_CALL");
        assert_eq!(app.state().count, 1);
        assert_eq!(evaluations.load(Ordering::SeqCst), 1);
    });
}

#[test]
fn snapshots_reuse_fixed_components_with_current_data() {
    block_on(async {
        let evaluations = Arc::new(AtomicUsize::new(0));
        let template_evaluations = Arc::clone(&evaluations);
        let (mut app, messages) = counter_application(move || {
            template_evaluations.fetch_add(1, Ordering::SeqCst);
            counter_view()
        })
        .mount("mounted.counter")
        .unwrap();
        let initial = messages.into_iter().next().unwrap();
        assert_eq!(app.snapshot(), initial);

        app.handle_message(command("mounted.counter", "increment", "increment"))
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
    let (first, first_messages) = counter_application(move || {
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
    let (_second, second_messages) = counter_application(move || {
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
        let (mut app, _) = counter_application(move || {
            root_counts.fetch_add(1, Ordering::SeqCst);
            let nested_counts = Arc::clone(&nested_counts);
            let nested = move || {
                nested_counts.fetch_add(1, Ordering::SeqCst);
                text("Nested")
            };
            column((
                nested(),
                button(text("Increment"), commands::functions::increment(1)),
            ))
        })
        .mount("main")
        .unwrap();

        app.handle_message(command("main", "increment", "increment"))
            .await
            .unwrap();
        let messages = app
            .handle_message(command("main", "unknown", "unknown"))
            .await
            .unwrap();
        assert_error(&messages, "UNKNOWN_FUNCTION");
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

fn command(surface_id: &str, id: &str, name: &str) -> RendererToAgentMessage {
    let mut call = FunctionCall::new(name).catalog_id(CATALOG_ID);
    if name == "increment" {
        call = call.arg("amount", 1);
    }
    RendererToAgentMessage::CallAgentFunction(CallAgentFunctionMessage {
        version: ProtocolVersion::V1_0,
        call_agent_function: CallAgentFunction::new(surface_id, id, call)
            .expect("explicit catalog"),
    })
}

fn assert_error(messages: &[AgentToRendererMessage], code: &str) {
    assert_eq!(messages.len(), 1);
    let AgentToRendererMessage::AgentFunctionResponse(response) = &messages[0] else {
        panic!("errors must not include updates");
    };
    assert!(matches!(
        response.agent_function_response.result(),
        FunctionResult::Error(error) if error.code == code
    ));
}

fn text(value: impl Into<DynamicString>) -> Element {
    let value: DynamicString = value.into();
    Element::new(Component::new("", "Text")).property("text", value)
}

fn button(child: impl Into<Element>, action: impl Into<Action>) -> Element {
    Element::new(Component::new("", "Button"))
        .child("child", child)
        .action("action", action)
}

fn column(children: impl IntoChildren) -> Element {
    Element::new(Component::new("", "Column")).children("children", children)
}
