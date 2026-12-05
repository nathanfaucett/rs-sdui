use std::iter::once;

use a2ui::{
    CallAgentFunction, CallAgentFunctionMessage, FunctionCall, ProtocolVersion,
    RendererToAgentMessage,
};
use futures::executor::block_on;
use sdui::{A2uiData, Application, CatalogDefinition, Command, Template};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::support::{column, text};

#[derive(A2uiData, Clone, Debug, Serialize)]
struct Counter {
    count: i64,
}

#[derive(A2uiData, Clone, Debug, Serialize)]
struct Item {
    id: String,
}

#[derive(A2uiData, Clone, Debug, Serialize)]
struct Parent {
    items: Vec<Item>,
}

const COMMANDS: CatalogDefinition = CatalogDefinition::new("dynamic:commands", "Dynamic commands");
const CHILD_COMMANDS: CatalogDefinition =
    CatalogDefinition::new("dynamic-child:commands", "Dynamic child commands");

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct Add {
    id: String,
}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct Replace {
    from: String,
    to: String,
}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct Reorder {}

#[derive(Command, Deserialize)]
#[command(catalog = CHILD_COMMANDS)]
struct Increment {
    amount: i64,
}

fn counter() -> Application<Counter> {
    Application::new("counter:components", Counter { count: 0 }, |scope| {
        let increment = Increment::handler(|state: &Counter, args: Increment| Counter {
            count: state.count + args.amount,
        });
        text(scope.paths().count()).command(increment)
    })
}

fn items_with_ids(items: &[Item]) -> Vec<Item> {
    items
        .iter()
        .map(|item| Item {
            id: item.id.clone(),
        })
        .collect()
}

fn parent(items: &[&str]) -> Application<Parent> {
    Application::new(
        "parent:components",
        Parent {
            items: items
                .iter()
                .map(|id| Item {
                    id: (*id).to_owned(),
                })
                .collect(),
        },
        |scope| {
            let add = Add::handler(|state: &Parent, args: Add| Parent {
                items: items_with_ids(&state.items)
                    .into_iter()
                    .chain(once(Item { id: args.id }))
                    .collect(),
            });
            let replace = Replace::handler(|state: &Parent, args: Replace| Parent {
                items: state
                    .items
                    .iter()
                    .map(|item| Item {
                        id: if item.id == args.from {
                            args.to.clone()
                        } else {
                            item.id.clone()
                        },
                    })
                    .collect(),
            });
            let reorder = Reorder::handler(|state: &Parent, _args: Reorder| Parent {
                items: state
                    .items
                    .iter()
                    .rev()
                    .map(|item| Item {
                        id: item.id.clone(),
                    })
                    .collect(),
            });
            column(Template::new(scope.paths().items(), |item| {
                counter().embed(item.id())
            }))
            .command(add)
            .command(replace)
            .command(reorder)
        },
    )
}

#[test]
fn adding_an_item_emits_parent_data_before_the_new_child() {
    block_on(async {
        let (mut app, initial) = parent(&["a", "b"]).mount("main").expect("dynamic mount");
        let initial = serde_json::to_value(initial).expect("initial JSON");
        assert_eq!(surface_ids(&initial), json!(["main", "main/a", "main/b"]));
        let host = initial[0]["createSurface"]["components"]
            .as_array()
            .expect("components")
            .iter()
            .find(|component| component["component"] == "ApplicationHost")
            .expect("dynamic application host");
        assert_eq!(host["targetSurfaceId"], json!("main/${id}"));

        let updates = app
            .handle_message(call("main", "add-c", "add", json!({"id": "c"})))
            .await
            .expect("add item");
        let updates = serde_json::to_value(updates).expect("update JSON");
        assert_eq!(updates[0]["updateDataModel"]["path"], json!("/items"));
        assert_eq!(updates[1]["createSurface"]["surfaceId"], json!("main/c"));
        assert_eq!(
            updates[2]["agentFunctionResponse"]["functionCallId"],
            json!("add-c")
        );
        assert_eq!(
            surface_ids(&serde_json::to_value(app.snapshot()).expect("snapshot JSON")),
            json!(["main", "main/a", "main/b", "main/c"])
        );
    });
}

#[test]
fn identity_changes_delete_then_update_then_create_and_preserve_other_children() {
    block_on(async {
        let (mut app, _) = parent(&["a", "b"]).mount("main").expect("dynamic mount");
        for (surface_id, call_id, amount) in [("main/a", "inc-a", 4), ("main/b", "inc-b", 2)] {
            app.handle_message(call_catalog(
                surface_id,
                call_id,
                CHILD_COMMANDS.id(),
                "increment",
                json!({"amount": amount}),
            ))
            .await
            .expect("child increment");
        }

        let updates = app
            .handle_message(call(
                "main",
                "replace-a",
                "replace",
                json!({"from": "a", "to": "c"}),
            ))
            .await
            .expect("replace identity");
        let updates = serde_json::to_value(updates).expect("update JSON");
        assert_eq!(updates[0]["deleteSurface"]["surfaceId"], json!("main/a"));
        assert_eq!(updates[1]["updateDataModel"]["path"], json!("/items"));
        assert_eq!(updates[2]["createSurface"]["surfaceId"], json!("main/c"));
        assert_eq!(
            updates[3]["agentFunctionResponse"]["functionCallId"],
            json!("replace-a")
        );

        let snapshot = serde_json::to_value(app.snapshot()).expect("snapshot JSON");
        assert_eq!(surface_ids(&snapshot), json!(["main", "main/b", "main/c"]));
        assert_eq!(
            snapshot[1]["createSurface"]["dataModel"],
            json!({"count": 2})
        );
        assert_eq!(
            snapshot[2]["createSurface"]["dataModel"],
            json!({"count": 0})
        );

        let reordered = app
            .handle_message(call("main", "reorder", "reorder", json!({})))
            .await
            .expect("reorder items");
        let reordered = serde_json::to_value(reordered).expect("reorder JSON");
        assert_eq!(reordered.as_array().expect("reorder messages").len(), 2);
        assert_eq!(reordered[0]["updateDataModel"]["path"], json!("/items"));
        assert!(reordered[1]["agentFunctionResponse"].is_object());
        assert_eq!(
            surface_ids(&serde_json::to_value(app.snapshot()).expect("reordered snapshot")),
            json!(["main", "main/b", "main/c"])
        );
    });
}

#[test]
fn duplicate_and_empty_identities_roll_back_the_complete_update() {
    block_on(async {
        let (mut app, _) = parent(&["a"]).mount("main").expect("dynamic mount");
        let before = serde_json::to_value(app.snapshot()).expect("initial snapshot");

        for (call_id, id) in [("duplicate", "a"), ("empty", ""), ("separator", "a/b")] {
            let updates = app
                .handle_message(call("main", call_id, "add", json!({"id": id})))
                .await
                .expect("invalid identities return correlated errors");
            let updates = serde_json::to_value(updates).expect("error JSON");
            assert_eq!(updates.as_array().expect("error messages").len(), 1);
            assert_eq!(
                updates[0]["agentFunctionResponse"]["functionCallId"],
                json!(call_id)
            );
            assert!(updates[0]["agentFunctionResponse"]["error"].is_object());
            assert_eq!(
                serde_json::to_value(app.snapshot()).expect("unchanged snapshot"),
                before
            );
        }
    });
}

#[test]
fn nested_collections_reconcile_beneath_their_own_surface() {
    block_on(async {
        let application = Application::new(
            "outer:components",
            Parent {
                items: vec![Item { id: "a".to_owned() }, Item { id: "b".to_owned() }],
            },
            |scope| {
                column(Template::new(scope.paths().items(), |item| {
                    parent(&["inner"]).embed(item.id())
                }))
            },
        );
        let (mut app, initial) = application.mount("main").expect("nested mount");
        let initial = serde_json::to_value(initial).expect("nested initial JSON");
        assert_eq!(
            surface_ids(&initial),
            json!(["main", "main/a", "main/a/inner", "main/b", "main/b/inner"])
        );

        let updates = app
            .handle_message(call("main/a", "nested-add", "add", json!({"id": "second"})))
            .await
            .expect("nested add");
        let updates = serde_json::to_value(updates).expect("nested update JSON");
        assert_eq!(updates[0]["updateDataModel"]["surfaceId"], json!("main/a"));
        assert_eq!(
            updates[1]["createSurface"]["surfaceId"],
            json!("main/a/second")
        );
        let snapshot = serde_json::to_value(app.snapshot()).expect("nested snapshot");
        assert_eq!(
            surface_ids(&snapshot),
            json!([
                "main",
                "main/a",
                "main/a/inner",
                "main/a/second",
                "main/b",
                "main/b/inner"
            ])
        );
    });
}

#[test]
fn invalid_initial_identities_fail_the_whole_mount() {
    for items in [&["a", "a"][..], &[""][..], &["a/b"][..]] {
        let error = parent(items)
            .mount("main")
            .expect_err("invalid dynamic mount");
        assert!(matches!(error, sdui::ApplicationError::InvalidView(_)));
    }
}

fn call(
    surface_id: &str,
    function_call_id: &str,
    name: &str,
    args: Value,
) -> RendererToAgentMessage {
    call_catalog(surface_id, function_call_id, COMMANDS.id(), name, args)
}

fn call_catalog(
    surface_id: &str,
    function_call_id: &str,
    catalog_id: &str,
    name: &str,
    args: Value,
) -> RendererToAgentMessage {
    let mut function = FunctionCall::new(name).catalog_id(catalog_id);
    let Value::Object(args) = args else {
        panic!("call arguments must be an object");
    };
    for (name, value) in args {
        function = function.arg(name, value);
    }
    RendererToAgentMessage::CallAgentFunction(CallAgentFunctionMessage {
        version: ProtocolVersion::V1_0,
        call_agent_function: CallAgentFunction::new(surface_id, function_call_id, function)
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
