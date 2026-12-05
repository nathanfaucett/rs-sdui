use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use a2ui::{
    AgentToRendererMessage, CallAgentFunction, CallAgentFunctionMessage, CheckRule, Event,
    FunctionCall, FunctionResult, ProtocolVersion, RendererToAgentMessage,
};
use futures::executor::block_on;
use sdui::{
    A2uiData, Application, CatalogDefinition, Command, Effect, Element, FormatTemplate, ViewScope,
};
use serde::{
    Deserialize, Serialize, Serializer,
    ser::{Error as _, SerializeStruct},
};
use serde_json::json;

use crate::support::{CATALOG_ID, button, column, text};

#[derive(A2uiData, Default, Serialize)]
struct Counter {
    count: i64,
}

#[derive(A2uiData, Serialize)]
struct Parent {
    left: Counter,
    right: Counter,
}

fn counter(initial: i64) -> Application<Counter> {
    Application::new("child:components", Counter { count: initial }, |scope| {
        text(scope.paths().count())
    })
}

fn parent(
    view: impl Fn(ViewScope<Parent>) -> Element + sdui::MaybeSend + sdui::MaybeSync + 'static,
) -> Application<Parent> {
    Application::new(
        CATALOG_ID,
        Parent {
            left: Counter { count: 1 },
            right: Counter { count: 2 },
        },
        view,
    )
}

const CHILD_COMMANDS: CatalogDefinition =
    CatalogDefinition::new("child:commands", "Child commands");
const LEFT_COMMANDS: &str = "child:commands:inline_2f6c656674";
const RIGHT_COMMANDS: &str = "child:commands:inline_2f7269676874";

#[derive(Command, Deserialize)]
#[command(catalog = CHILD_COMMANDS)]
struct Increment {
    amount: i64,
}

#[derive(Command, Deserialize)]
#[command(catalog = CHILD_COMMANDS)]
struct Load {}

fn command_counter(initial: i64) -> Application<Counter> {
    Application::new("child:components", Counter { count: initial }, |scope| {
        let count = scope.paths().count();
        let increment = Increment::handler(|state: &Counter, args: Increment| Counter {
            count: state.count + args.amount,
        });
        let load = Load::effect_handler(|state: &Counter, _args: Load| {
            let count = state.count;
            Effect::new(async move { Ok(Counter { count: count + 10 }) })
        });
        column((
            text(count.clone()),
            text(FunctionCall::new("formatString").catalog_id("basic").arg(
                "value",
                FormatTemplate::new("${count}").path("count", count.clone()),
            )),
            button(text("Increment"), increment.call(count.clone())),
        ))
        .action(
            "contextAction",
            Event::new("inspect").context("count", count.clone()),
        )
        .property(
            "checks",
            json!([CheckRule::new(
                FunctionCall::new("required")
                    .catalog_id("basic")
                    .arg("value", count),
            )]),
        )
        .command(load)
    })
}

#[test]
fn two_inline_instances_share_one_surface_and_parent_owned_state() {
    let (app, messages) = parent(|scope| {
        let paths = scope.paths();
        column((
            counter(90).inline(paths.left()),
            counter(100).inline(paths.right()),
        ))
    })
    .mount("main")
    .expect("inline mount");
    let initial = serde_json::to_value(&messages).expect("initial JSON");

    assert_eq!(messages.len(), 1);
    assert_eq!(
        initial,
        json!([{
            "version": "1.0",
            "createSurface": {
                "surfaceId": "main",
                "catalogId": CATALOG_ID,
                "components": [
                    {
                        "id": "root",
                        "component": "Column",
                        "children": [
                            "inline_2f6c656674_root",
                            "inline_2f7269676874_root"
                        ]
                    },
                    {
                        "id": "inline_2f6c656674_root",
                        "component": "Text",
                        "@catalogId": "child:components",
                        "text": {"@path": "/left/count"}
                    },
                    {
                        "id": "inline_2f7269676874_root",
                        "component": "Text",
                        "@catalogId": "child:components",
                        "text": {"@path": "/right/count"}
                    }
                ],
                "dataModel": {
                    "left": {"count": 1},
                    "right": {"count": 2}
                }
            }
        }])
    );
    assert_eq!(app.state().left.count, 1);
    assert_eq!(app.state().right.count, 2);
    assert_eq!(serde_json::to_value(app.snapshot()).unwrap()[0], initial[0]);

    let closed = app.close();
    assert_eq!(closed.len(), 1);
    assert!(matches!(
        &closed[0],
        AgentToRendererMessage::DeleteSurface(message)
            if message.delete_surface.surface_id == "main"
    ));
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one public scenario covers export, rendering, dispatch, effects, and snapshots"
)]
fn inline_commands_share_scoped_definitions_and_adapt_pure_and_effect_handlers() {
    let application = parent(|scope| {
        let paths = scope.paths();
        column((
            command_counter(90).inline(paths.left()),
            command_counter(100).inline(paths.right()),
        ))
    });
    let exported = application.export_catalogs().expect("catalog export");
    assert_eq!(exported.len(), 2);
    assert_eq!(exported[0]["catalogId"], json!(LEFT_COMMANDS));
    assert_eq!(exported[1]["catalogId"], json!(RIGHT_COMMANDS));
    assert!(exported[0]["functions"]["increment"].is_object());
    assert!(exported[0]["functions"]["load"].is_object());

    block_on(async {
        let (mut app, messages) = application.mount("main").expect("command mount");
        assert_eq!(app.catalog_documents(), exported);
        let initial = serde_json::to_value(messages).expect("initial command JSON");
        let components = initial[0]["createSurface"]["components"]
            .as_array()
            .expect("components");
        let actions: Vec<_> = components
            .iter()
            .filter(|component| component["component"] == "Button")
            .map(|component| component["action"]["functionCall"].clone())
            .collect();
        assert_eq!(actions.len(), 2);
        assert_eq!(
            actions[0],
            json!({
                "@call": "increment",
                "catalogId": LEFT_COMMANDS,
                "args": {"amount": {"@path": "/left/count"}}
            })
        );
        assert_eq!(
            actions[1],
            json!({
                "@call": "increment",
                "catalogId": RIGHT_COMMANDS,
                "args": {"amount": {"@path": "/right/count"}}
            })
        );
        let left_root = components
            .iter()
            .find(|component| component["id"] == "inline_2f6c656674_root")
            .expect("left inline root");
        assert_eq!(
            left_root["contextAction"]["event"]["context"]["count"],
            json!({"@path": "/left/count"})
        );
        assert_eq!(
            left_root["checks"][0]["condition"]["args"]["value"],
            json!({"@path": "/left/count"})
        );
        assert_eq!(
            left_root["checks"][0]["condition"]["catalogId"],
            json!("basic")
        );
        let renderer_call = components
            .iter()
            .find(|component| component["text"]["@call"] == "formatString")
            .expect("renderer formatting call");
        assert_eq!(
            renderer_call["text"],
            json!({
                "@call": "formatString",
                "catalogId": "basic",
                "args": {"value": "${/left/count}"}
            })
        );

        let mut resolved_call: FunctionCall =
            serde_json::from_value(actions[0].clone()).expect("rendered call");
        resolved_call.args.insert("amount".to_owned(), json!(3));
        let messages = app
            .handle_message(RendererToAgentMessage::CallAgentFunction(
                CallAgentFunctionMessage {
                    version: ProtocolVersion::V1_0,
                    call_agent_function: CallAgentFunction::new("main", "left", resolved_call)
                        .expect("explicit catalog"),
                },
            ))
            .await
            .expect("rendered command");
        assert_eq!(
            serde_json::to_value(messages).unwrap(),
            json!([
                {
                    "version": "1.0",
                    "updateDataModel": {
                        "surfaceId": "main",
                        "path": "/left/count",
                        "value": 4
                    }
                },
                {
                    "version": "1.0",
                    "updateDataModel": {
                        "surfaceId": "main",
                        "path": "/right/count",
                        "value": 2
                    }
                },
                {
                    "version": "1.0",
                    "agentFunctionResponse": {
                        "functionCallId": "left",
                        "value": null
                    }
                }
            ])
        );
        assert_eq!(app.state().left.count, 4);
        assert_eq!(app.state().right.count, 2);

        let messages = app
            .handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                "right-effect",
                FunctionCall::new("load").catalog_id(RIGHT_COMMANDS),
            )))
            .await
            .expect("direct effect");
        assert_eq!(messages.len(), 3);
        assert_eq!(app.state().left.count, 4);
        assert_eq!(app.state().right.count, 12);
        let snapshot = serde_json::to_value(app.snapshot()).expect("snapshot JSON")[0].clone();
        assert_eq!(
            snapshot["createSurface"]["components"],
            initial[0]["createSurface"]["components"]
        );
        assert_eq!(
            snapshot["createSurface"]["dataModel"],
            json!({"left": {"count": 4}, "right": {"count": 12}})
        );
    });
}

#[derive(A2uiData, Serialize)]
struct Outer {
    inner: Counter,
}

#[derive(A2uiData, Serialize)]
struct NestedParent {
    branch: Outer,
}

const NESTED_COMMANDS: &str = "child:commands:inline_2f6272616e63682f696e6e6572";

fn outer_counter() -> Application<Outer> {
    Application::new(
        "outer:components",
        Outer {
            inner: Counter { count: 90 },
        },
        |scope| column(command_counter(100).inline(scope.paths().inner())),
    )
}

#[test]
fn nested_inline_composition_uses_the_full_static_path() {
    let application = Application::new(
        CATALOG_ID,
        NestedParent {
            branch: Outer {
                inner: Counter { count: 1 },
            },
        },
        |scope| outer_counter().inline(scope.paths().branch()),
    );
    let exported = application
        .export_catalogs()
        .expect("nested catalog export");
    assert_eq!(exported.len(), 1);
    assert_eq!(exported[0]["catalogId"], json!(NESTED_COMMANDS));

    block_on(async {
        let (mut app, messages) = application.mount("main").expect("nested mount");
        let initial = serde_json::to_value(messages).expect("nested initial JSON");
        let components = initial[0]["createSurface"]["components"]
            .as_array()
            .expect("nested components");
        let outer = &components[0];
        assert_eq!(outer["id"], json!("root"));
        assert_eq!(outer["@catalogId"], json!("outer:components"));
        assert_eq!(
            outer["children"],
            json!(["inline_2f6272616e63682f696e6e6572_root"])
        );
        let button = components
            .iter()
            .find(|component| component["component"] == "Button")
            .expect("nested command button");
        assert_eq!(
            button["action"]["functionCall"],
            json!({
                "@call": "increment",
                "catalogId": NESTED_COMMANDS,
                "args": {"amount": {"@path": "/branch/inner/count"}}
            })
        );
        assert_eq!(
            button["@catalogId"],
            json!("child:components"),
            "the inner application keeps its component catalog"
        );

        let messages = app
            .handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                "nested",
                FunctionCall::new("increment")
                    .catalog_id(NESTED_COMMANDS)
                    .arg("amount", 4),
            )))
            .await
            .expect("nested command");
        assert_eq!(messages.len(), 2);
        assert_eq!(app.state().branch.inner.count, 5);
        let snapshot = serde_json::to_value(app.snapshot()).expect("nested snapshot")[0].clone();
        assert_eq!(
            snapshot["createSurface"]["dataModel"],
            json!({"branch": {"inner": {"count": 5}}})
        );
        assert_eq!(
            snapshot["createSurface"]["components"],
            initial[0]["createSurface"]["components"]
        );
    });
}

#[derive(A2uiData)]
struct FragileChild {
    count: i64,
    #[serde(skip)]
    fail_serialization: bool,
}

impl Serialize for FragileChild {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.fail_serialization {
            return Err(S::Error::custom("injected child serialization failure"));
        }
        let mut state = serializer.serialize_struct("FragileChild", 1)?;
        state.serialize_field("count", &self.count)?;
        state.end()
    }
}

#[derive(A2uiData)]
struct FailureParent {
    left: FragileChild,
    right: FragileChild,
    #[serde(skip)]
    fail_parent: Arc<AtomicBool>,
}

impl Serialize for FailureParent {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.fail_parent.load(Ordering::SeqCst) {
            return Err(S::Error::custom("injected parent serialization failure"));
        }
        let mut state = serializer.serialize_struct("FailureParent", 2)?;
        state.serialize_field("left", &self.left)?;
        state.serialize_field("right", &self.right)?;
        state.end()
    }
}

#[derive(Command, Deserialize)]
#[command(catalog = CHILD_COMMANDS)]
struct Reject {}

#[derive(Command, Deserialize)]
#[command(catalog = CHILD_COMMANDS)]
struct FailEffect {}

#[derive(Command, Deserialize)]
#[command(catalog = CHILD_COMMANDS)]
struct FailSerialization {}

fn fragile_counter() -> Application<FragileChild> {
    Application::new(
        "child:components",
        FragileChild {
            count: 90,
            fail_serialization: false,
        },
        |scope| {
            let increment =
                Increment::handler(|state: &FragileChild, args: Increment| FragileChild {
                    count: state.count + args.amount,
                    fail_serialization: false,
                });
            let reject = Reject::handler(|_: &FragileChild, _| {
                Err::<FragileChild, sdui::BoxError>("injected child transition failure".into())
            });
            let fail_effect = FailEffect::effect_handler(|_: &FragileChild, _| {
                Effect::new(async { Err(io::Error::other("injected child effect failure").into()) })
            });
            let fail_serialization =
                FailSerialization::handler(|_: &FragileChild, _| FragileChild {
                    count: 99,
                    fail_serialization: true,
                });
            button(text("Increment"), increment.call(scope.paths().count()))
                .command(reject)
                .command(fail_effect)
                .command(fail_serialization)
        },
    )
}

#[test]
fn inline_failures_roll_back_the_complete_parent_without_partial_updates() {
    let fail_parent = Arc::new(AtomicBool::new(false));
    let application = Application::new(
        CATALOG_ID,
        FailureParent {
            left: FragileChild {
                count: 1,
                fail_serialization: false,
            },
            right: FragileChild {
                count: 2,
                fail_serialization: false,
            },
            fail_parent: Arc::clone(&fail_parent),
        },
        |scope| {
            let paths = scope.paths();
            column((
                fragile_counter().inline(paths.left()),
                fragile_counter().inline(paths.right()),
            ))
        },
    );

    block_on(async {
        let (mut app, _) = application.mount("main").expect("failure mount");
        let initial = serde_json::to_value(app.snapshot()).expect("initial failure snapshot");
        for (id, name) in [
            ("child-transition", "reject"),
            ("child-effect", "failEffect"),
            ("child-serialization", "failSerialization"),
        ] {
            let messages = app
                .handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                    id,
                    FunctionCall::new(name).catalog_id(LEFT_COMMANDS),
                )))
                .await
                .expect("failed commands return standard responses");
            assert_execution_error(&messages, id);
            assert_eq!(app.state().left.count, 1);
            assert_eq!(app.state().right.count, 2);
            assert!(!app.state().left.fail_serialization);
            assert_eq!(
                serde_json::to_value(app.snapshot()).expect("rollback snapshot"),
                initial
            );
        }

        fail_parent.store(true, Ordering::SeqCst);
        let messages = app
            .handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                "parent-serialization",
                FunctionCall::new("increment")
                    .catalog_id(LEFT_COMMANDS)
                    .arg("amount", 5),
            )))
            .await
            .expect("parent serialization failure returns a standard response");
        assert_execution_error(&messages, "parent-serialization");
        assert_eq!(app.state().left.count, 1);
        assert_eq!(app.state().right.count, 2);
        assert_eq!(
            serde_json::to_value(app.snapshot()).expect("parent rollback snapshot"),
            initial
        );

        fail_parent.store(false, Ordering::SeqCst);
        let messages = app
            .handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                "after-rollback",
                FunctionCall::new("increment")
                    .catalog_id(LEFT_COMMANDS)
                    .arg("amount", 5),
            )))
            .await
            .expect("runtime remains usable after rollback");
        assert!(matches!(
            messages.last(),
            Some(AgentToRendererMessage::AgentFunctionResponse(response))
                if response.agent_function_response.function_call_id() == "after-rollback"
        ));
        assert_eq!(app.state().left.count, 6);
        assert_eq!(app.state().right.count, 2);
    });
}

#[test]
fn duplicate_inline_slots_fail_export_and_mount_before_messages() {
    let application = parent(|scope| {
        let left = scope.paths().left();
        column((
            command_counter(90).inline(left.clone()),
            command_counter(100).inline(left),
        ))
    });

    let export_error = application.export_catalogs().expect_err("duplicate export");
    assert!(export_error.to_string().contains(LEFT_COMMANDS));
    assert!(
        export_error
            .to_string()
            .contains("different handler registrations")
    );
    let mount_error = application.mount("main").err().expect("duplicate mount");
    assert!(mount_error.to_string().contains(LEFT_COMMANDS));
}

#[test]
fn duplicate_inline_component_ids_fail_mount() {
    let error = parent(|scope| {
        let left = scope.paths().left();
        column((counter(90).inline(left.clone()), counter(100).inline(left)))
    })
    .mount("main")
    .err()
    .expect("duplicate component IDs");

    assert!(error.to_string().contains("inline_2f6c656674_root"));
    assert!(error.to_string().contains("duplicated"));
}

fn assert_execution_error(messages: &[AgentToRendererMessage], id: &str) {
    assert_eq!(messages.len(), 1);
    let AgentToRendererMessage::AgentFunctionResponse(message) = &messages[0] else {
        panic!("failures must not include data updates");
    };
    assert_eq!(message.agent_function_response.function_call_id(), id);
    assert!(matches!(
        message.agent_function_response.result(),
        FunctionResult::Error(error) if error.code == "EXECUTION_ERROR"
    ));
}

fn call_message(id: &str, call: FunctionCall) -> CallAgentFunctionMessage {
    CallAgentFunctionMessage {
        version: ProtocolVersion::V1_0,
        call_agent_function: CallAgentFunction::new("main", id, call).expect("explicit catalog"),
    }
}
