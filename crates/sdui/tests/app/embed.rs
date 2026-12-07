use a2ui::{
    CallAgentFunction, CallAgentFunctionMessage, Component, FunctionCall, ProtocolVersion,
    RendererToAgentMessage,
};
use futures::executor::block_on;
use sdui::{
    A2uiData, APPLICATION_HOST_CATALOG_ID, Application, ApplicationError, CatalogDefinition,
    Command, Element,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::support::{button, column, text};

#[derive(A2uiData, Clone, Debug, Serialize)]
struct Counter {
    count: i64,
}

#[derive(A2uiData, Clone, Debug, Serialize)]
struct InlineParent {
    child: Counter,
}

const COMMANDS: CatalogDefinition = CatalogDefinition::new("embed:commands", "Embed commands");
const CONFLICTING_COMMANDS: CatalogDefinition =
    CatalogDefinition::new("embed:commands", "Conflicting embed commands");

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct Increment {
    amount: i64,
}

#[derive(Command, Deserialize)]
#[command(catalog = CONFLICTING_COMMANDS)]
struct OtherIncrement {
    amount: i64,
}

fn counter(initial: i64) -> Application<Counter> {
    Application::new("embed:components", Counter { count: initial }, |scope| {
        let increment = Increment::handler(|state: &Counter, args: Increment| Counter {
            count: state.count + args.amount,
        });
        button(text(scope.paths().count()), increment.call(1))
    })
}

fn conflicting_counter(initial: i64) -> Application<Counter> {
    Application::new("embed:components", Counter { count: initial }, |scope| {
        let increment = OtherIncrement::handler(|state: &Counter, args: OtherIncrement| Counter {
            count: state.count + args.amount,
        });
        button(text(scope.paths().count()), increment.call(1))
    })
}

fn inline_wrapper(initial: i64) -> Application<InlineParent> {
    Application::new(
        "wrapper:components",
        InlineParent {
            child: Counter { count: initial },
        },
        |scope| counter(0).inline(scope.paths().child()),
    )
}

fn counter_with_embed() -> Application<Counter> {
    Application::new("inline:components", Counter { count: 99 }, |scope| {
        let increment = Increment::handler(|state: &Counter, args: Increment| Counter {
            count: state.count + args.amount,
        });
        column((
            button(text(scope.paths().count()), increment.call(1)),
            inline_wrapper(10).embed("leaf"),
        ))
    })
}

fn two_children() -> Application<Counter> {
    Application::new("parent:components", Counter { count: 100 }, |_| {
        column((counter(1).embed("left"), counter(10).embed("right")))
    })
}

#[test]
fn two_embedded_instances_route_actions_and_snapshot_independent_state() {
    block_on(async {
        let (mut app, initial) = two_children().mount("main").expect("embedded mount");
        let initial = serde_json::to_value(initial).expect("initial JSON");
        assert_eq!(
            surface_ids(&initial),
            json!(["main", "main/left", "main/right"])
        );

        let updates = app
            .handle_message(call("main/right", "right-call", 2))
            .await
            .expect("right child call");
        assert_eq!(
            serde_json::to_value(updates).expect("updates JSON"),
            json!([
                {
                    "version": "1.0",
                    "updateDataModel": {
                        "surfaceId": "main/right",
                        "path": "/count",
                        "value": 12
                    }
                },
                {
                    "version": "1.0",
                    "agentFunctionResponse": {
                        "functionCallId": "right-call",
                        "value": null
                    }
                }
            ])
        );

        let left_updates = app
            .handle_message(call("main/left", "left-call", 3))
            .await
            .expect("left child call");
        assert_eq!(
            serde_json::to_value(&left_updates[0]).expect("left update JSON")["updateDataModel"]["surfaceId"],
            json!("main/left")
        );

        let snapshot = serde_json::to_value(app.snapshot()).expect("snapshot JSON");
        assert_eq!(
            surface_ids(&snapshot),
            json!(["main", "main/left", "main/right"])
        );
        assert_eq!(
            snapshot[0]["createSurface"]["dataModel"],
            json!({"count": 100})
        );
        assert_eq!(
            snapshot[1]["createSurface"]["dataModel"],
            json!({"count": 4})
        );
        assert_eq!(
            snapshot[2]["createSurface"]["dataModel"],
            json!({"count": 12})
        );
        assert_eq!(app.state().count, 100);
    });
}

#[test]
fn recursive_snapshots_and_close_follow_surface_hierarchy_order() {
    block_on(async {
        let application = Application::new("root:components", Counter { count: 100 }, |_| {
            Application::new("middle:components", Counter { count: 50 }, |_| {
                column((text("Middle"), counter(7).embed("leaf")))
            })
            .embed("middle")
        });
        let (mut app, initial) = application.mount("main").expect("recursive mount");
        let initial = serde_json::to_value(initial).expect("initial JSON");
        assert_eq!(
            surface_ids(&initial),
            json!(["main", "main/middle", "main/middle/leaf"])
        );
        assert_eq!(serde_json::to_value(app.snapshot()).unwrap(), initial);

        let updates = app
            .handle_message(call("main/middle/leaf", "leaf-call", 5))
            .await
            .expect("recursive routing");
        assert_eq!(
            serde_json::to_value(&updates[0]).unwrap()["updateDataModel"]["surfaceId"],
            json!("main/middle/leaf")
        );

        let unknown = app
            .handle_message(call("main/missing", "missing-call", 1))
            .await
            .expect("unknown surfaces use standard errors");
        assert_eq!(unknown.len(), 1);
        assert_eq!(
            serde_json::to_value(&unknown[0]).unwrap()["agentFunctionResponse"]["functionCallId"],
            json!("missing-call")
        );
        assert_eq!(
            serde_json::to_value(&unknown[0]).unwrap()["agentFunctionResponse"]["error"]["code"],
            json!("INVALID_FUNCTION_CALL")
        );

        let closed = serde_json::to_value(app.close()).expect("close JSON");
        assert_eq!(
            Value::Array(
                closed
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|message| message["deleteSurface"]["surfaceId"].clone())
                    .collect()
            ),
            json!(["main/middle/leaf", "main/middle", "main"])
        );
    });
}

#[test]
fn inline_and_embed_compose_recursively_beneath_the_nearest_state_owner() {
    block_on(async {
        let application = Application::new(
            "root:components",
            InlineParent {
                child: Counter { count: 2 },
            },
            |scope| counter_with_embed().inline(scope.paths().child()),
        );
        let (mut app, initial) = application.mount("main").expect("recursive composition");
        let initial = serde_json::to_value(initial).unwrap();
        let child_surface = "main/inline_2f6368696c64:leaf";
        assert_eq!(surface_ids(&initial), json!(["main", child_surface]));
        let host = initial[0]["createSurface"]["components"]
            .as_array()
            .unwrap()
            .iter()
            .find(|component| component["component"] == "ApplicationHost")
            .expect("inline view contains an embedded host");
        assert_eq!(host["targetSurfaceId"], json!(child_surface));

        let root_updates = app
            .handle_message(call_catalog(
                "main",
                "root-inline",
                "embed:commands:inline_2f6368696c64",
                1,
            ))
            .await
            .expect("root inline command");
        assert_eq!(
            serde_json::to_value(&root_updates[0]).unwrap()["updateDataModel"],
            json!({"surfaceId": "main", "path": "/child/count", "value": 3})
        );

        let child_updates = app
            .handle_message(call_catalog(
                child_surface,
                "embedded-inline",
                "embed:commands:inline_2f6368696c64",
                2,
            ))
            .await
            .expect("embedded inline command");
        assert_eq!(
            serde_json::to_value(&child_updates[0]).unwrap()["updateDataModel"],
            json!({"surfaceId": child_surface, "path": "/child/count", "value": 12})
        );

        let snapshot = serde_json::to_value(app.snapshot()).unwrap();
        assert_eq!(
            snapshot[0]["createSurface"]["dataModel"],
            json!({"child": {"count": 3}})
        );
        assert_eq!(
            snapshot[1]["createSurface"]["dataModel"],
            json!({"child": {"count": 12}})
        );
    });
}

#[test]
fn recursive_catalogs_deduplicate_and_conflicts_fail_before_messages() {
    let application = Application::new("root:components", Counter { count: 100 }, |_| {
        column((
            Application::new("middle:components", Counter { count: 50 }, |_| {
                counter(7).embed("leaf")
            })
            .embed("middle"),
            counter(9).embed("other"),
        ))
    });
    let exported = application.export_catalogs().expect("recursive export");
    assert_eq!(exported.len(), 2);
    assert_eq!(exported[0]["catalogId"], json!("embed:commands"));
    assert_eq!(exported[1]["catalogId"], json!(APPLICATION_HOST_CATALOG_ID));
    let (mounted, _) = application.mount("main").expect("recursive bootstrap");
    assert_eq!(mounted.catalog_documents(), exported);

    let conflicting = Application::new("root:components", Counter { count: 100 }, |_| {
        column((
            counter(1).embed("left"),
            conflicting_counter(2).embed("right"),
        ))
    });
    let export_error = conflicting.export_catalogs().expect_err("export conflict");
    assert!(export_error.to_string().contains("conflicting documents"));
    let mount_error = conflicting.mount("main").expect_err("mount conflict");
    assert!(mount_error.to_string().contains("conflicting documents"));
}

#[test]
fn duplicate_names_and_invalid_child_views_return_no_hierarchy() {
    let duplicate = Application::new("root:components", Counter { count: 100 }, |_| {
        column((counter(1).embed("same"), counter(2).embed("same")))
    })
    .mount("main")
    .expect_err("duplicate child identity");
    assert!(matches!(
        duplicate,
        ApplicationError::InvalidView(message) if message.contains("main/same")
    ));

    let invalid = Application::new("root:components", Counter { count: 100 }, |_| {
        Application::new("bad:components", Counter { count: 1 }, |_| {
            Element::new(Component::new("", "Surface"))
        })
        .embed("bad")
    })
    .mount("main")
    .expect_err("invalid child view");
    assert!(matches!(
        invalid,
        ApplicationError::InvalidView(message) if message.contains("Surface")
    ));
}

fn call(surface_id: &str, function_call_id: &str, amount: i64) -> RendererToAgentMessage {
    call_catalog(surface_id, function_call_id, "embed:commands", amount)
}

fn call_catalog(
    surface_id: &str,
    function_call_id: &str,
    catalog_id: &str,
    amount: i64,
) -> RendererToAgentMessage {
    RendererToAgentMessage::CallAgentFunction(CallAgentFunctionMessage {
        version: ProtocolVersion::V1_0,
        call_agent_function: CallAgentFunction::new(
            surface_id,
            function_call_id,
            FunctionCall::new("increment")
                .catalog_id(catalog_id)
                .arg("amount", amount),
        )
        .expect("explicit command catalog"),
    })
}

fn surface_ids(messages: &Value) -> Value {
    Value::Array(
        messages
            .as_array()
            .expect("message array")
            .iter()
            .map(|message| message["createSurface"]["surfaceId"].clone())
            .collect(),
    )
}
