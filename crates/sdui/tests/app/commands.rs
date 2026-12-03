use std::io;

use a2ui::{
    AgentToRendererMessage, CallAgentFunction, CallAgentFunctionMessage, FunctionCall,
    FunctionResponse, FunctionResult, ProtocolVersion, RendererToAgentMessage,
};
use futures::executor::block_on;
use sdui::{A2uiData, Application, Effect, Element, function::CatalogSet};
use serde::{
    Serialize, Serializer,
    ser::{Error as _, SerializeStruct},
};
use serde_json::{Value, json};

use crate::support::{CATALOG_ID, button, column, text};

#[allow(
    dead_code,
    reason = "generated catalogs include helpers unused by this test"
)]
mod generated {
    include!(concat!(env!("OUT_DIR"), "/a2ui_catalogs.rs"));
}
use generated::commands;

#[derive(A2uiData, Default, Serialize)]
struct Counter {
    count: i64,
}

fn view() -> Element {
    column((
        text(Counter::paths().count()),
        button(text("Increment"), commands::functions::increment(1)),
    ))
}

fn application() -> Application<Counter> {
    let catalogs = CatalogSet::from_json(include_str!("command_catalog.json"))
        .expect("the command catalog must compile offline");
    let mut application =
        Application::new(CATALOG_ID, Counter::default(), view).with_catalogs(catalogs);
    commands::functions::IncrementFunction::register(
        &mut application,
        |state: &Counter, args: commands::functions::IncrementArgs| Counter {
            count: state.count + args.amount,
        },
    )
    .expect("increment registration");
    commands::functions::SetCountFunction::register(
        &mut application,
        |_: &Counter, args: commands::functions::SetCountArgs| Counter { count: args.value },
    )
    .expect("setCount registration");
    application
}

#[test]
fn fallback_and_component_free_calls_share_commands_and_current_state() {
    block_on(async {
        let (mut app, initial) = application().mount("main").expect("mount");
        let initial = serde_json::to_value(initial).expect("initial JSON");
        let fallback_action = initial[0]["createSurface"]["components"]
            .as_array()
            .expect("components")
            .iter()
            .find(|component| component["component"] == "Button")
            .expect("fallback button")["action"]
            .clone();
        assert_eq!(
            fallback_action,
            json!({
                "functionCall": {
                    "@call": "increment",
                    "catalogId": CATALOG_ID,
                    "args": {"amount": 1}
                }
            })
        );

        let fallback_call: FunctionCall =
            serde_json::from_value(fallback_action["functionCall"].clone())
                .expect("fallback function call");
        let fallback_message = call_message("fallback-call", fallback_call);
        assert!(
            serde_json::to_value(&fallback_message).expect("call JSON")["callAgentFunction"]
                .get("sourceComponentId")
                .is_none()
        );
        let messages = app
            .handle_message(RendererToAgentMessage::CallAgentFunction(fallback_message))
            .await
            .expect("fallback command");
        assert_eq!(app.state().count, 1);
        assert_eq!(
            serde_json::to_value(messages).expect("message JSON"),
            json!([
                {
                    "version": "1.0",
                    "updateDataModel": {
                        "surfaceId": "main",
                        "path": "/count",
                        "value": 1
                    }
                },
                {
                    "version": "1.0",
                    "agentFunctionResponse": {
                        "functionCallId": "fallback-call",
                        "value": null
                    }
                }
            ])
        );

        let direct_increment = FunctionCall::new("increment")
            .catalog_id(CATALOG_ID)
            .arg("amount", 1);
        let messages = app
            .handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                "direct-increment",
                direct_increment,
            )))
            .await
            .expect("the fallback command also executes without a component");
        assert_eq!(app.state().count, 2);
        assert!(matches!(
            messages.last(),
            Some(AgentToRendererMessage::AgentFunctionResponse(response))
                if response.agent_function_response.function_call_id() == "direct-increment"
        ));

        let direct_call = FunctionCall::new("setCount")
            .catalog_id(CATALOG_ID)
            .arg("value", 8);
        let messages = app
            .handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                "direct-call",
                direct_call,
            )))
            .await
            .expect("component-free command");
        assert_eq!(app.state().count, 8);
        assert!(matches!(
            messages.last(),
            Some(AgentToRendererMessage::AgentFunctionResponse(response))
                if response.agent_function_response.function_call_id() == "direct-call"
        ));
        assert_eq!(
            serde_json::to_value(app.snapshot()).expect("snapshot JSON")["createSurface"]["dataModel"],
            json!({"count": 8})
        );
    });
}

#[test]
fn invalid_calls_return_correlated_errors_and_preserve_state() {
    block_on(async {
        let (mut app, _) = application().mount("main").expect("mount");
        let initial = serde_json::to_value(app.snapshot()).expect("initial snapshot");
        let invalid_calls = [
            (
                "missing-field",
                FunctionCall::new("increment").catalog_id(CATALOG_ID),
            ),
            (
                "unknown-field",
                FunctionCall::new("increment")
                    .catalog_id(CATALOG_ID)
                    .arg("amount", 1)
                    .arg("unknown", "not in the schema"),
            ),
            (
                "wrong-type",
                FunctionCall::new("increment")
                    .catalog_id(CATALOG_ID)
                    .arg("amount", "one"),
            ),
        ];
        for (id, call) in invalid_calls {
            let messages = app
                .handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                    id, call,
                )))
                .await
                .expect("invalid calls return standard responses");
            assert_error(&messages, id, "INVALID_FUNCTION_CALL");
            assert_eq!(app.state().count, 0);
            assert_eq!(
                serde_json::to_value(app.snapshot()).expect("snapshot"),
                initial
            );
        }

        for (id, catalog_id, name) in [
            ("unknown-function", CATALOG_ID, "missing"),
            ("wrong-catalog", "test:other", "increment"),
        ] {
            let call = FunctionCall::new(name).catalog_id(catalog_id);
            let messages = app
                .handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                    id, call,
                )))
                .await
                .expect("unknown calls return standard responses");
            assert_error(&messages, id, "UNKNOWN_FUNCTION");
            assert_eq!(app.state().count, 0);
        }

        let call = FunctionCall::new("increment")
            .catalog_id(CATALOG_ID)
            .arg("amount", 1);
        let messages = app
            .handle_message(RendererToAgentMessage::CallAgentFunction(
                call_message_for_surface("other", "wrong-surface", call),
            ))
            .await
            .expect("wrong surfaces return standard responses");
        assert_error(&messages, "wrong-surface", "INVALID_FUNCTION_CALL");
        assert_eq!(app.state().count, 0);
        assert_eq!(
            serde_json::to_value(app.snapshot()).expect("snapshot"),
            initial
        );
    });
}

#[test]
fn renderer_responses_and_errors_are_accepted_without_state_changes() {
    block_on(async {
        let (mut app, _) = application().mount("main").expect("mount");
        let initial = serde_json::to_value(app.snapshot()).expect("initial snapshot");
        let stale_response =
            FunctionResponse::success("stale-response", Value::Null).into_renderer_message();
        let messages = app
            .handle_message(stale_response)
            .await
            .expect("stale responses follow standard ignore behavior");
        assert_eq!(messages, Vec::new());
        assert_eq!(app.state().count, 0);
        assert_eq!(
            serde_json::to_value(app.snapshot()).expect("snapshot"),
            initial
        );

        let error = RendererToAgentMessage::Error(a2ui::ErrorMessage {
            version: ProtocolVersion::V1_0,
            error: a2ui::RendererError::Generic(a2ui::GenericError {
                code: "EXPRESSION_ERROR".to_owned(),
                message: "renderer expression failed".to_owned(),
                surface_id: Some("main".to_owned()),
                function_call_id: Some("stale-response".to_owned()),
                additional: serde_json::Map::new(),
            }),
        });
        let messages = app
            .handle_message(error)
            .await
            .expect("standard renderer errors are accepted");
        assert_eq!(messages, Vec::new());
        assert_eq!(app.state().count, 0);
        assert_eq!(
            serde_json::to_value(app.snapshot()).expect("snapshot"),
            initial
        );
    });
}

#[derive(Debug, Default)]
struct FallibleCounter {
    count: i64,
    fail_serialization: bool,
}

impl Serialize for FallibleCounter {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.fail_serialization {
            return Err(S::Error::custom("injected serialization failure"));
        }
        let mut state = serializer.serialize_struct("FallibleCounter", 1)?;
        state.serialize_field("count", &self.count)?;
        state.end()
    }
}

fn fallible_application() -> Application<FallibleCounter> {
    let catalogs = CatalogSet::from_json(include_str!("command_catalog.json"))
        .expect("the command catalog must compile offline");
    let mut application = Application::new(CATALOG_ID, FallibleCounter::default(), || {
        text("Command failures")
    })
    .with_catalogs(catalogs);
    commands::functions::FailTransitionFunction::register(
        &mut application,
        |_: &FallibleCounter,
         _: commands::functions::FailTransitionArgs|
         -> Result<FallibleCounter, sdui::BoxError> {
            Err("injected transition failure".into())
        },
    )
    .expect("transition registration");
    commands::functions::FailEffectFunction::register_effect(
        &mut application,
        |_: &FallibleCounter, _: commands::functions::FailEffectArgs| {
            Effect::<FallibleCounter>::new(async {
                Err(io::Error::other("injected effect failure").into())
            })
        },
    )
    .expect("effect registration");
    commands::functions::FailSerializationFunction::register(
        &mut application,
        |_: &FallibleCounter, _: commands::functions::FailSerializationArgs| FallibleCounter {
            count: 99,
            fail_serialization: true,
        },
    )
    .expect("serialization registration");
    commands::functions::LoadFunction::register_effect(
        &mut application,
        |_: &FallibleCounter, _: commands::functions::LoadArgs| {
            Effect::new(async {
                Ok::<_, sdui::BoxError>(FallibleCounter {
                    count: 42,
                    fail_serialization: false,
                })
            })
        },
    )
    .expect("load registration");
    application
}

#[test]
fn command_failures_are_atomic_and_effects_use_the_same_contract() {
    block_on(async {
        let (mut app, _) = fallible_application().mount("main").expect("mount");
        let initial = serde_json::to_value(app.snapshot()).expect("initial snapshot");
        for (id, name) in [
            ("transition-failure", "failTransition"),
            ("effect-failure", "failEffect"),
            ("serialization-failure", "failSerialization"),
        ] {
            let call = FunctionCall::new(name).catalog_id(CATALOG_ID);
            let messages = app
                .handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                    id, call,
                )))
                .await
                .expect("failed commands return standard responses");
            assert_error(&messages, id, "EXECUTION_ERROR");
            assert_eq!(app.state().count, 0);
            assert!(!app.state().fail_serialization);
            assert_eq!(
                serde_json::to_value(app.snapshot()).expect("snapshot"),
                initial
            );
        }

        let call = FunctionCall::new("load").catalog_id(CATALOG_ID);
        let messages = app
            .handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                "effect-success",
                call,
            )))
            .await
            .expect("effect command");
        assert_eq!(app.state().count, 42);
        assert!(matches!(
            &messages[0],
            AgentToRendererMessage::UpdateDataModel(message)
                if message.update_data_model.value == json!(42)
        ));
        assert!(matches!(
            messages.last(),
            Some(AgentToRendererMessage::AgentFunctionResponse(response))
                if response.agent_function_response.function_call_id() == "effect-success"
        ));
        assert_eq!(
            serde_json::to_value(app.snapshot()).expect("snapshot")["createSurface"]["dataModel"],
            json!({"count": 42})
        );
    });
}

fn assert_error(messages: &[AgentToRendererMessage], id: &str, code: &str) {
    assert_eq!(messages.len(), 1);
    let AgentToRendererMessage::AgentFunctionResponse(message) = &messages[0] else {
        panic!("errors must not include data updates");
    };
    assert_eq!(message.agent_function_response.function_call_id(), id);
    let FunctionResult::Error(error) = message.agent_function_response.result() else {
        panic!("expected a standard function error");
    };
    assert_eq!(error.code, code);
}

fn call_message(id: &str, call: FunctionCall) -> CallAgentFunctionMessage {
    call_message_for_surface("main", id, call)
}

fn call_message_for_surface(
    surface_id: &str,
    id: &str,
    call: FunctionCall,
) -> CallAgentFunctionMessage {
    CallAgentFunctionMessage {
        version: ProtocolVersion::V1_0,
        call_agent_function: CallAgentFunction::new(surface_id, id, call)
            .expect("explicit catalog ID"),
    }
}
