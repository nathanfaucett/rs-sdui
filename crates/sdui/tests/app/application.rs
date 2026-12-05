use std::{collections::BTreeMap, io};

use a2ui::{
    ActionEvent, ActionMessage, AgentToRendererMessage, CallAgentFunction,
    CallAgentFunctionMessage, Event, FunctionCall, FunctionResult, ProtocolVersion,
    RendererToAgentMessage,
};
use futures::{
    executor::block_on,
    io::{AsyncReadExt, Cursor},
};
use sdui::{
    A2uiData, Application, Effect, Element, FormatTemplate, MountedApplication, Template, ViewScope,
};
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::support::{
    CATALOG_ID, FailEffect, Increment, Load, Mutate, SetCount, button, column, text,
};

#[derive(A2uiData, Clone, Debug, Default, Serialize)]
struct Counter {
    count: i64,
}

fn counter_view(scope: ViewScope<Counter>) -> Element {
    let increment = Increment::handler(|state: &Counter, args: Increment| Counter {
        count: state.count + args.amount,
    });
    let set_count = SetCount::handler(|_: &Counter, args: SetCount| Counter { count: args.value });
    column((
        text(scope.paths().count()),
        button(text("Increment"), increment.call(1)),
        button(text("Restore"), set_count.call(1)),
    ))
}

fn counter() -> Application<Counter> {
    Application::new(CATALOG_ID, Counter::default(), counter_view)
}

fn mounted_counter() -> MountedApplication<Counter> {
    let (app, _) = counter().mount("main").unwrap();
    app
}

#[test]
fn embed_mounts_an_isolated_child_surface() {
    let application = Application::new(CATALOG_ID, Counter::default(), |_| {
        column((
            text("Parent"),
            Application::new(CATALOG_ID, Counter { count: 7 }, |scope| {
                text(scope.paths().count())
            })
            .embed("counter"),
        ))
    });

    let (_app, messages) = application.mount("main").unwrap();

    assert_eq!(
        serde_json::to_value(messages).unwrap(),
        json!([
            {
                "version": "1.0",
                "createSurface": {
                    "surfaceId": "main",
                    "catalogId": CATALOG_ID,
                    "components": [
                        {
                            "id": "root",
                            "component": "Column",
                            "children": ["root_i0", "root_i1"]
                        },
                        { "id": "root_i0", "component": "Text", "text": "Parent" },
                        {
                            "id": "root_i1",
                            "component": "ApplicationHost",
                            "@catalogId": "https://sdui.dev/catalogs/application-host/v1/catalog.json",
                            "targetSurfaceId": "main/counter"
                        }
                    ],
                    "dataModel": { "count": 0 }
                }
            },
            {
                "version": "1.0",
                "createSurface": {
                    "surfaceId": "main/counter",
                    "catalogId": CATALOG_ID,
                    "components": [
                        {
                            "id": "root",
                            "component": "Text",
                            "text": { "@path": "/count" }
                        }
                    ],
                    "dataModel": { "count": 7 }
                }
            }
        ])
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
fn template_children_emit_standard_references_and_relative_event_context() {
    let initial = ListState {
        items: vec![ListItem {
            id: 7,
            label: "First".to_owned(),
        }],
    };
    let (_app, messages) = Application::new(CATALOG_ID, initial, |scope| {
        column(Template::new(scope.paths().items(), |item| {
            button(
                text(item.label()),
                Event::new("clear").context("id", item.id()),
            )
        }))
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
}

#[test]
fn scoped_paths_work_in_function_arguments_and_format_templates() {
    let (_app, messages) = Application::new(CATALOG_ID, Counter::default(), |scope| {
        let count = scope.paths().count();
        column((
            text(FunctionCall::new("required").arg("value", count.clone())),
            text(
                FunctionCall::new("formatString").arg(
                    "value",
                    FormatTemplate::new("${count} ${pluralize(value:${count})}")
                        .path("count", count.clone()),
                ),
            ),
            button(text("Clear"), Event::new("clear").context("count", count)),
        ))
    })
    .mount("main")
    .unwrap();

    let components = &serde_json::to_value(messages).unwrap()[0]["createSurface"]["components"];
    assert_eq!(
        components[0]["children"],
        json!(["root_i0", "root_i1", "root_i2"])
    );
    assert_eq!(
        components[1]["text"]["args"]["value"],
        json!({"@path": "/count"})
    );
    assert_eq!(
        components[2]["text"]["args"]["value"],
        json!("${/count} ${pluralize(value:${/count})}")
    );
    assert_eq!(
        components[3]["action"]["event"]["context"]["count"],
        json!({"@path": "/count"})
    );
}

#[test]
fn components_render_state_and_commands() {
    block_on(async {
        let mut app = mounted_counter();
        let messages = app
            .handle_message(call("main", "increment", "increment"))
            .await
            .unwrap();
        assert_eq!(app.state().count, 1);
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(matches!(
            &messages[0],
            AgentToRendererMessage::UpdateDataModel(message)
                if message.update_data_model.path.as_deref() == Some("/count")
                    && message.update_data_model.value == json!(1)
        ));

        let messages = app
            .handle_message(call("main", "unknown", "unknown"))
            .await
            .unwrap();
        assert_error(&messages, "UNKNOWN_FUNCTION");
        assert_eq!(app.state().count, 1);

        let messages = app
            .handle_message(call("other", "wrong-surface", "increment"))
            .await
            .unwrap();
        assert_error(&messages, "INVALID_FUNCTION_CALL");
        assert_eq!(app.state().count, 1);

        // A no-op still repairs input changes made only inside the renderer.
        let messages = app
            .handle_message(call("main", "restore", "setCount"))
            .await
            .unwrap();
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(matches!(
            &messages[0],
            AgentToRendererMessage::UpdateDataModel(message)
                if message.update_data_model.path.as_deref() == Some("/count")
                    && message.update_data_model.value == json!(1)
        ));
    });
}

#[derive(A2uiData, Serialize)]
struct Detail {
    detail_hidden: bool,
}

#[test]
fn visibility_changes_emit_only_data_and_keep_snapshot_components_fixed() {
    block_on(async {
        let application = Application::new(
            CATALOG_ID,
            Detail {
                detail_hidden: false,
            },
            |scope| {
                let mutate = Mutate::handler(|_: &Detail, _| Detail {
                    detail_hidden: true,
                });
                column((
                    text("Detail").property(
                        "@accessibility",
                        json!({"hidden": scope.paths().detail_hidden()}),
                    ),
                    button(text("Hide detail"), mutate.call()),
                ))
            },
        );
        let (mut app, messages) = application.mount("main").unwrap();
        let initial = serde_json::to_value(&messages[0]).unwrap();
        let messages = app
            .handle_message(call("main", "hide", "mutate"))
            .await
            .unwrap();
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(matches!(
            &messages[0],
            AgentToRendererMessage::UpdateDataModel(message)
                if message.update_data_model.path.as_deref() == Some("/detail_hidden")
        ));

        let snapshot = serde_json::to_value(app.snapshot()).unwrap()[0].clone();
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
        let application = Application::new(CATALOG_ID, Counter::default(), move |_| {
            let load_input = input.clone();
            let load = Load::effect_handler(move |_: &Counter, _| {
                let mut input = load_input.clone();
                Effect::new(async move {
                    let mut value = String::new();
                    input.read_to_string(&mut value).await?;
                    let count = value.parse()?;
                    Ok(Counter { count })
                })
            });
            let fail = FailEffect::effect_handler(|_: &Counter, _| {
                Effect::<Counter>::new(async {
                    Err(io::Error::other("injected effect failure").into())
                })
            });
            column((
                button(text("Load"), load.call()),
                button(text("Fail"), fail.call()),
            ))
        });
        let (mut app, _) = application.mount("main").unwrap();

        assert_send(app.handle_message(call("main", "load", "load")))
            .await
            .unwrap();
        assert_eq!(app.state().count, 42);
        let components = serde_json::to_value(app.snapshot()).unwrap()[0].clone();
        let messages = app
            .handle_message(call("main", "fail", "failEffect"))
            .await
            .unwrap();
        assert_error(&messages, "EXECUTION_ERROR");
        assert_eq!(app.state().count, 42);
        assert_eq!(
            serde_json::to_value(app.snapshot()).unwrap()[0]["createSurface"]["components"],
            components["createSurface"]["components"]
        );
    });
}

#[derive(Serialize)]
struct MapState {
    profile: BTreeMap<String, i32>,
}

#[test]
fn key_removal_replaces_the_smallest_parent_object() {
    block_on(async {
        let initial = MapState {
            profile: BTreeMap::from([("age".to_owned(), 1), ("name".to_owned(), 2)]),
        };
        let application = Application::new(CATALOG_ID, initial, |_| {
            let mutate = Mutate::handler(|state: &MapState, _| {
                let mut profile = state.profile.clone();
                profile.remove("age");
                MapState { profile }
            });
            button(text("Remove age"), mutate.call())
        });
        let (mut app, _) = application.mount("main").unwrap();
        let messages = app
            .handle_message(call("main", "remove", "mutate"))
            .await
            .unwrap();
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(matches!(
            &messages[0],
            AgentToRendererMessage::UpdateDataModel(message)
                if message.update_data_model.path.as_deref() == Some("/profile")
                    && message.update_data_model.value == json!({"name": 2})
        ));
    });
}

#[test]
fn unchanged_unbound_state_emits_only_a_success_response() {
    block_on(async {
        let application = Application::new(CATALOG_ID, Counter::default(), |_| {
            let mutate = Mutate::handler(|state: &Counter, _| Counter { count: state.count });
            button(text("Noop"), mutate.call())
        });
        let (mut app, _) = application.mount("main").unwrap();
        let messages = app
            .handle_message(call("main", "noop", "mutate"))
            .await
            .unwrap();
        assert_eq!(messages.len(), 1);
        assert!(matches!(
            &messages[0],
            AgentToRendererMessage::AgentFunctionResponse(response)
                if response.agent_function_response.result() == &FunctionResult::Value(Value::Null)
        ));
    });
}

#[test]
fn standard_events_have_no_high_level_state_handler() {
    block_on(async {
        let (mut app, messages) = Application::new(CATALOG_ID, Counter::default(), |_| {
            button(text("Event"), Event::new("notify"))
        })
        .mount("main")
        .unwrap();
        assert_eq!(
            serde_json::to_value(messages).unwrap()[0]["createSurface"]["components"][0]["action"],
            json!({"event": {"name": "notify"}})
        );

        let messages = app
            .handle_message(RendererToAgentMessage::Action(action(
                "root", "notify", "main",
            )))
            .await
            .expect("standard events remain valid renderer messages");
        assert_eq!(messages, Vec::new());
        assert_eq!(app.state().count, 0);
    });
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

fn call(surface_id: &str, id: &str, name: &str) -> RendererToAgentMessage {
    let mut function = FunctionCall::new(name).catalog_id(CATALOG_ID);
    match name {
        "increment" => function = function.arg("amount", 1),
        "setCount" => function = function.arg("value", 1),
        _ => {}
    }
    RendererToAgentMessage::CallAgentFunction(CallAgentFunctionMessage {
        version: ProtocolVersion::V1_0,
        call_agent_function: CallAgentFunction::new(surface_id, id, function)
            .expect("explicit catalog"),
    })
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

#[cfg(not(target_arch = "wasm32"))]
const fn assert_send<T: Send>(value: T) -> T {
    value
}

#[cfg(target_arch = "wasm32")]
const fn assert_send<T>(value: T) -> T {
    value
}
