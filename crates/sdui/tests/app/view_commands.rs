use std::io;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use a2ui::{
    AgentToRendererMessage, CallAgentFunction, CallAgentFunctionMessage, Component, DataBinding,
    FunctionCall, FunctionResult, ProtocolVersion, RendererToAgentMessage,
};
use futures::executor::block_on;
use sdui::{A2uiData, Application, CatalogDefinition, Command, CommandValue, Element, Template};
use serde::Deserialize;
use serde_json::{Map, json};

use crate::support::{CATALOG_ID, button, column, text};

const COMMANDS: CatalogDefinition = CatalogDefinition::new(CATALOG_ID, "Test application commands");

#[derive(Default, serde::Serialize)]
struct Counter {
    count: i64,
}

/// Increments the counter.
#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct Increment {
    amount: i64,
}

fn view() -> Element {
    let increment = Increment::handler(|state: &Counter, args: Increment| Counter {
        count: state.count + args.amount,
    });
    button(text("Increment"), increment.call(1))
}

fn application() -> Application<Counter> {
    Application::new(CATALOG_ID, Counter::default(), view)
}

#[test]
fn rust_defined_commands_export_render_and_execute() {
    let application = application();
    let catalogs = application.export_catalogs().expect("catalog export");
    assert_eq!(catalogs.len(), 1);
    assert_eq!(
        catalogs[0],
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "$id": CATALOG_ID,
            "protocolVersion": "1.0",
            "title": "Test application commands",
            "catalogId": CATALOG_ID,
            "components": {},
            "functions": {
                "increment": {
                    "type": "object",
                    "description": "Increments the counter.",
                    "returnType": "void",
                    "properties": {
                        "@call": {"const": "increment"},
                        "catalogId": {"type": "string"},
                        "args": {
                            "type": "object",
                            "properties": {
                                "amount": {"$ref": "common_types.json#/$defs/DynamicNumber"}
                            },
                            "required": ["amount"],
                            "additionalProperties": false
                        }
                    },
                    "required": ["@call", "args"],
                    "unevaluatedProperties": false,
                    "allowedCallers": "rendererOrAgent"
                }
            },
            "$defs": {
                "anyFunction": {
                    "oneOf": [{"$ref": "#/functions/increment"}]
                }
            }
        })
    );

    block_on(async {
        let (mut app, initial) = application.mount("main").expect("mount");
        let initial = serde_json::to_value(initial).expect("initial JSON");
        assert_eq!(
            initial[0]["createSurface"]["components"][0]["action"],
            json!({
                "functionCall": {
                    "@call": "increment",
                    "catalogId": CATALOG_ID,
                    "args": {"amount": 1}
                }
            })
        );

        let call = FunctionCall::new("increment")
            .catalog_id(CATALOG_ID)
            .arg("amount", 2);
        app.handle_message(RendererToAgentMessage::CallAgentFunction(
            CallAgentFunctionMessage {
                version: ProtocolVersion::V1_0,
                call_agent_function: CallAgentFunction::new("main", "direct", call)
                    .expect("explicit catalog"),
            },
        ))
        .await
        .expect("direct command");
        assert_eq!(app.state().count, 2);
    });
}

#[derive(A2uiData, Default, serde::Serialize)]
struct Form {
    name: String,
    count: u64,
    enabled: bool,
    filter: String,
    note: Option<String>,
}

#[derive(Clone, Copy, CommandValue, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Filter {
    All,
    Active,
    Completed,
}

/// Updates the form.
#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SetValues {
    /// Supplies the display name.
    user_name: String,
    count: u64,
    enabled: bool,
    filter: Filter,
    note: Option<String>,
}

/// Clears the form.
#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct Clear {}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one public runtime scenario covers schemas, actions, validation, and dispatch"
)]
fn typed_arguments_and_headless_commands_share_the_public_runtime() {
    fn application() -> Application<Form> {
        Application::new(CATALOG_ID, Form::default(), || {
            let set = SetValues::handler(|_state: &Form, args: SetValues| Form {
                name: args.user_name,
                count: args.count,
                enabled: args.enabled,
                filter: match args.filter {
                    Filter::All => "all",
                    Filter::Active => "active",
                    Filter::Completed => "completed",
                }
                .to_owned(),
                note: args.note,
            });
            let clear = Clear::handler(|_state: &Form, _args: Clear| Form::default());
            column((
                button(
                    text("Set"),
                    set.call(
                        DataBinding::new("name"),
                        DataBinding::new("count"),
                        true,
                        Filter::Active,
                    )
                    .note("from view"),
                ),
                text("Headless").command(clear),
            ))
        })
    }

    let application = application();
    let first = application.export_catalogs().expect("first export");
    let second = application.export_catalogs().expect("second export");
    assert_eq!(
        serde_json::to_string(&first).unwrap(),
        serde_json::to_string(&second).unwrap()
    );
    assert_eq!(first[0]["functions"].as_object().unwrap().len(), 2);
    assert_eq!(
        first[0]["functions"]["setValues"]["properties"]["args"],
        json!({
            "type": "object",
            "properties": {
                "userName": {
                    "$ref": "common_types.json#/$defs/DynamicString",
                    "description": "Supplies the display name."
                },
                "count": {"$ref": "common_types.json#/$defs/DynamicNumber"},
                "enabled": {"$ref": "common_types.json#/$defs/DynamicBoolean"},
                "filter": {"type": "string", "enum": ["all", "active", "completed"]},
                "note": {"$ref": "common_types.json#/$defs/DynamicString"}
            },
            "required": ["userName", "count", "enabled", "filter"],
            "additionalProperties": false
        })
    );
    assert_eq!(first[0]["functions"]["clear"]["required"], json!(["@call"]));

    block_on(async {
        let (mut app, initial) = application.mount("main").expect("mount");
        let initial = serde_json::to_value(initial).unwrap();
        assert_eq!(
            initial[0]["createSurface"]["components"][1]["action"],
            json!({"functionCall": {
                "@call": "setValues",
                "catalogId": CATALOG_ID,
                "args": {
                    "userName": {"@path": "name"},
                    "count": {"@path": "count"},
                    "enabled": true,
                    "filter": "active",
                    "note": "from view"
                }
            }})
        );
        let set = FunctionCall::new("setValues")
            .catalog_id(CATALOG_ID)
            .arg("userName", "Ada")
            .arg("count", 7)
            .arg("enabled", true)
            .arg("filter", "completed");
        app.handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
            "set", set,
        )))
        .await
        .unwrap();
        assert_eq!(app.state().name, "Ada");
        assert_eq!(app.state().count, 7);
        assert_eq!(app.state().filter, "completed");
        assert_eq!(app.state().note, None);

        for (id, call) in [
            (
                "fractional",
                FunctionCall::new("setValues")
                    .catalog_id(CATALOG_ID)
                    .arg("userName", "Ada")
                    .arg("count", 1.5)
                    .arg("enabled", true)
                    .arg("filter", "all"),
            ),
            (
                "missing",
                FunctionCall::new("setValues").catalog_id(CATALOG_ID),
            ),
            (
                "unknown",
                FunctionCall::new("setValues")
                    .catalog_id(CATALOG_ID)
                    .arg("userName", "Ada")
                    .arg("count", 7)
                    .arg("enabled", true)
                    .arg("filter", "all")
                    .arg("extra", true),
            ),
        ] {
            app.handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                id, call,
            )))
            .await
            .unwrap();
            assert_eq!(app.state().count, 7);
        }

        app.handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
            "clear",
            FunctionCall::new("clear").catalog_id(CATALOG_ID),
        )))
        .await
        .unwrap();
        assert_eq!(app.state().count, 0);
        assert_eq!(app.state().name, "");
    });
}

fn call_message(id: &str, call: FunctionCall) -> CallAgentFunctionMessage {
    CallAgentFunctionMessage {
        version: ProtocolVersion::V1_0,
        call_agent_function: CallAgentFunction::new("main", id, call).expect("explicit catalog"),
    }
}

#[derive(A2uiData, Default, serde::Serialize)]
struct ListState {
    count: i64,
    items: Vec<ListItem>,
}

#[derive(A2uiData, Clone, Default, serde::Serialize)]
struct ListItem {
    id: u64,
}

fn nested_application(evaluations: Arc<AtomicUsize>) -> Application<ListState> {
    Application::new(CATALOG_ID, ListState::default(), move || {
        evaluations.fetch_add(1, Ordering::SeqCst);
        let increment = Increment::handler(|state: &ListState, args: Increment| ListState {
            count: state.count + args.amount,
            items: state.items.clone(),
        });
        let clone = increment.clone();
        column((
            button(text("Direct child"), increment.call(1)),
            column(vec![button(text("Child list"), clone.call(2))]),
            Element::new(Component::new("", "References")).child_references(
                "children",
                "componentId",
                [(Map::new(), button(text("Reference"), increment.call(3)))],
            ),
            column(Template::new(
                ListState::paths().items(),
                button(text("Template"), increment.call(DataBinding::new("id"))),
            )),
        ))
    })
}

#[test]
fn collection_walks_all_child_relations_once_and_deduplicates_clones() {
    let evaluations = Arc::new(AtomicUsize::new(0));
    let exported = nested_application(Arc::new(AtomicUsize::new(0)))
        .export_catalogs()
        .unwrap();
    assert_eq!(exported[0]["functions"].as_object().unwrap().len(), 1);

    block_on(async {
        let (mut app, _) = nested_application(Arc::clone(&evaluations))
            .mount("main")
            .expect("nested commands collect");
        assert_eq!(evaluations.load(Ordering::SeqCst), 1);
        app.handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
            "nested",
            FunctionCall::new("increment")
                .catalog_id(CATALOG_ID)
                .arg("amount", 4),
        )))
        .await
        .unwrap();
        assert_eq!(app.state().count, 4);
        let _ = app.snapshot();
        assert_eq!(evaluations.load(Ordering::SeqCst), 1);
    });
}

#[test]
fn collection_rejects_conflicts_and_state_type_mismatches() {
    let conflicting = Application::new(CATALOG_ID, Counter::default(), || {
        let first = Increment::handler(|state: &Counter, args: Increment| Counter {
            count: state.count + args.amount,
        });
        let second = Increment::handler(|state: &Counter, args: Increment| Counter {
            count: state.count - args.amount,
        });
        column((
            button(text("First"), first.call(1)),
            button(text("Second"), second.call(1)),
        ))
    });
    for error in [
        conflicting.export_catalogs().unwrap_err(),
        conflicting.mount("main").err().expect("mount conflict"),
    ] {
        assert!(
            error
                .to_string()
                .contains("different handler registrations")
        );
        assert!(error.to_string().contains("test:catalog:increment"));
    }

    let mismatch = Application::new(CATALOG_ID, Counter::default(), || {
        text("Wrong state").command(Increment::handler(|_state: &Form, _args| Form::default()))
    });
    let error = mismatch.export_catalogs().unwrap_err();
    assert!(error.to_string().contains("instead of"));
    assert!(error.to_string().contains("test:catalog:increment"));
}

const OTHER_METADATA: CatalogDefinition = CatalogDefinition::new(CATALOG_ID, "Other title");

#[derive(Command, Deserialize)]
#[command(catalog = OTHER_METADATA)]
struct Other {}

#[test]
fn collection_rejects_incompatible_catalog_metadata() {
    let application = Application::new(CATALOG_ID, Counter::default(), || {
        text("Metadata")
            .command(Clear::handler(|_state: &Counter, _args| Counter::default()))
            .command(Other::handler(|_state: &Counter, _args| Counter::default()))
    });
    let error = application.export_catalogs().unwrap_err();
    assert!(error.to_string().contains("incompatible metadata"));
}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct Load {}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct FailEffect {}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct Reject {}

#[test]
fn view_owned_effects_and_failures_preserve_runtime_contracts() {
    let application = Application::new(CATALOG_ID, Counter::default(), || {
        let load = Load::effect_handler(|_state: &Counter, _args: Load| {
            sdui::Effect::new(async { Ok(Counter { count: 42 }) })
        });
        let fail = FailEffect::effect_handler(|_state: &Counter, _args: FailEffect| {
            sdui::Effect::new(async { Err(io::Error::other("injected effect failure").into()) })
        });
        let reject = Reject::handler(|_state: &Counter, _args: Reject| {
            Err::<Counter, sdui::BoxError>("injected transition failure".into())
        });
        text("Effects").command(load).command(fail).command(reject)
    });

    block_on(async {
        let (mut app, _) = application.mount("main").unwrap();
        assert_send(
            app.handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                "load",
                FunctionCall::new("load").catalog_id(CATALOG_ID),
            ))),
        )
        .await
        .unwrap();
        assert_eq!(app.state().count, 42);

        for (id, name) in [("effect", "failEffect"), ("transition", "reject")] {
            let messages = app
                .handle_message(RendererToAgentMessage::CallAgentFunction(call_message(
                    id,
                    FunctionCall::new(name).catalog_id(CATALOG_ID),
                )))
                .await
                .unwrap();
            assert_eq!(messages.len(), 1);
            let AgentToRendererMessage::AgentFunctionResponse(response) = &messages[0] else {
                panic!("failure must not emit state updates");
            };
            assert_eq!(response.agent_function_response.function_call_id(), id);
            assert!(matches!(
                response.agent_function_response.result(),
                FunctionResult::Error(error) if error.code == "EXECUTION_ERROR"
            ));
            assert_eq!(app.state().count, 42);
        }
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
