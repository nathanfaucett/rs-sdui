//! Integration tests for the reactive todo application.

use a2ui::{
    ActionEvent, ActionMessage, AgentToRendererMessage, CallAgentFunctionMessage, ProtocolVersion,
    RendererToAgentMessage,
};
use futures::executor::block_on;
use sdui_todo::{TodoApp, TodoInstance, mount};
use serde_json::{Value, json};

const SURFACE_ID: &str = "main";

type Output = reactive_ui::RenderOutput<reactive_ui_a2ui::A2uiMessage>;
type Message = reactive_ui_a2ui::A2uiMessage;

fn surface() -> (TodoInstance, reactive_ui::Signal<sdui_todo::TodoApp>) {
    block_on(mount(SURFACE_ID)).expect("todo must mount")
}

fn create_surface(output: &Output) -> &a2ui::CreateSurfaceMessage {
    match &output.messages[0] {
        Message::Agent(AgentToRendererMessage::CreateSurface(surface)) => surface,
        _ => panic!("expected one createSurface message"),
    }
}

fn data_model(output: &Output) -> Value {
    Value::Object(
        create_surface(output)
            .create_surface
            .data_model
            .clone()
            .expect("createSurface must carry a data model")
            .0,
    )
}

fn component_props(output: &Output, id: &str) -> Value {
    create_surface(output)
        .create_surface
        .components
        .as_deref()
        .unwrap_or_default()
        .iter()
        .find(|component| component.id() == Some(id))
        .map_or_else(
            || panic!("component {id} must exist"),
            |component| Value::Object(component.0.clone()),
        )
}

fn component_type(output: &Output, id: &str) -> Option<String> {
    create_surface(output)
        .create_surface
        .components
        .as_deref()
        .unwrap_or_default()
        .iter()
        .find(|component| component.id() == Some(id))
        .and_then(|component| component.name().map(str::to_owned))
}

fn call(function_call_id: &str, name: &str, args: Value) -> RendererToAgentMessage {
    let mut function_call = a2ui::FunctionCall::new(name).catalog_id(sdui_todo::COMMAND_CATALOG_ID);
    if let Value::Object(entries) = args {
        for (name, value) in entries {
            function_call = function_call.arg(name, value);
        }
    }
    RendererToAgentMessage::CallAgentFunction(CallAgentFunctionMessage {
        version: ProtocolVersion::V1_0,
        call_agent_function: a2ui::CallAgentFunction::new(
            SURFACE_ID,
            function_call_id,
            function_call,
        )
        .expect("call must build"),
    })
}

fn respond(instance: &mut TodoInstance, message: &RendererToAgentMessage) -> Vec<Message> {
    block_on(instance.handle_message(message)).expect("message must render")
}

/// One `@path` argument built from a typed data-model path.
fn binding(path: &reactive_ui::DataPath) -> Value {
    json!({"@path": path.as_str()})
}

#[test]
fn mount_creates_the_empty_list() {
    let (instance, _app) = surface();
    let output = instance.initial_output();

    assert_eq!(output.messages.len(), 1);
    assert_eq!(component_type(output, "root"), Some("Column".to_owned()));
    assert_eq!(
        data_model(output),
        json!({"draft": "", "summary": {"remainingText": "0 tasks remaining"}})
    );
}

#[test]
fn adding_a_task_mounts_one_row() {
    let (mut instance, app) = surface();

    let messages = respond(
        &mut instance,
        &call("call-1", "addTodo", json!({"title": "write tests"})),
    );

    let response = messages
        .iter()
        .find_map(|message| match message {
            Message::Agent(AgentToRendererMessage::AgentFunctionResponse(response)) => {
                Some(response)
            }
            _ => None,
        })
        .expect("add must answer with a function response");
    assert_eq!(
        response.agent_function_response.function_call_id(),
        "call-1"
    );
    assert_eq!(app.get().todos.len(), 1);

    // The new row mounts with one updateComponents batch.
    assert!(messages.iter().any(|message| matches!(
        message,
        Message::Agent(AgentToRendererMessage::UpdateComponents(_))
    )));
    let snapshot = instance.snapshot().expect("snapshot must render");
    let model = data_model(&snapshot);
    let id = app.get().todos[0].id;
    assert_eq!(
        model.pointer(TodoApp::paths().todos(id).title().as_str()),
        Some(&json!("write tests"))
    );
}

#[test]
fn toggling_a_task_updates_the_data_model_only() {
    let (mut instance, app) = surface();
    respond(
        &mut instance,
        &call("call-1", "addTodo", json!({"title": "write tests"})),
    );
    let id = app.get().todos[0].id;

    let messages = respond(
        &mut instance,
        &call("call-2", "toggleTodo", json!({"id": id})),
    );

    assert!(messages.iter().any(|message| matches!(
        message,
        Message::Agent(AgentToRendererMessage::UpdateDataModel(_))
    )));
    assert!(app.get().todos[0].completed);
    let _ = component_props(instance.initial_output(), "root");
}

#[test]
fn setting_the_filter_swaps_the_filter_buttons() {
    let (mut instance, _app) = surface();

    respond(
        &mut instance,
        &call("call-1", "setFilter", json!({"filter": "active"})),
    );

    let snapshot = instance.snapshot().expect("snapshot must render");
    assert_eq!(
        data_model(&snapshot),
        json!({"draft": "", "summary": {"remainingText": "0 tasks remaining"}})
    );
    // Exactly one filter button is primary, and it is the selected one.
    let components = create_surface(&snapshot)
        .create_surface
        .components
        .clone()
        .unwrap_or_default();
    let primary = components
        .iter()
        .filter(|component| action_name(component) == Some("setFilter"))
        .filter(|component| component.0.get("variant") == Some(&json!("primary")))
        .collect::<Vec<_>>();
    assert_eq!(primary.len(), 1);
    let child = primary[0]
        .0
        .get("child")
        .and_then(Value::as_str)
        .expect("the filter button has a label child");
    let label = components
        .iter()
        .find(|component| component.id() == Some(child))
        .and_then(|component| component.0.get("text"))
        .cloned();
    assert_eq!(label, Some(json!("Active")));
}

/// The function name behind a component action, when it has one.
fn action_name(component: &a2ui::Component) -> Option<&str> {
    component
        .0
        .get("action")
        .and_then(|action| action.get("functionCall"))
        .and_then(|call| call.get("@call"))
        .and_then(Value::as_str)
}

#[test]
fn clear_completed_mounts_only_with_completed_tasks() {
    let (mut instance, app) = surface();
    let has_clear = |output: &Output| {
        create_surface(output)
            .create_surface
            .components
            .as_deref()
            .unwrap_or_default()
            .iter()
            .any(|component| action_name(component) == Some("clearCompleted"))
    };
    assert!(!has_clear(instance.initial_output()));

    respond(
        &mut instance,
        &call("call-1", "addTodo", json!({"title": "Done"})),
    );
    let id = app.get().todos[0].id;
    respond(
        &mut instance,
        &call("call-2", "toggleTodo", json!({"id": id})),
    );

    let snapshot = instance.snapshot().expect("snapshot must render");
    assert!(has_clear(&snapshot));
}

#[test]
fn deleting_the_last_task_removes_the_row() {
    let (mut instance, app) = surface();
    respond(
        &mut instance,
        &call("call-1", "addTodo", json!({"title": "write tests"})),
    );
    let id = app.get().todos[0].id;

    let messages = respond(
        &mut instance,
        &call("call-2", "deleteTodo", json!({"id": id})),
    );

    assert_eq!(app.get().todos, Vec::new());
    assert!(messages.iter().any(|message| matches!(
        message,
        Message::Agent(AgentToRendererMessage::UpdateComponents(_))
    )));
}

#[test]
fn adding_a_task_from_the_draft_binding_uses_the_resolver() {
    let (mut instance, app) = surface();
    app.update(|app| app.draft = "From the draft".to_owned());

    let messages = respond(
        &mut instance,
        &call(
            "call-1",
            "addTodo",
            json!({"title": binding(&TodoApp::paths().draft())}),
        ),
    );

    assert_eq!(app.get().todos.len(), 1);
    assert_eq!(app.get().todos[0].title, "From the draft");
    assert!(messages.iter().any(|message| matches!(
        message,
        Message::Agent(AgentToRendererMessage::AgentFunctionResponse(_))
    )));
}

#[test]
fn renaming_a_task_resolves_the_live_title_binding() {
    let (mut instance, app) = surface();
    respond(
        &mut instance,
        &call("call-1", "addTodo", json!({"title": "Original"})),
    );
    let id = app.get().todos[0].id;
    // The client edits the data model before saving, so the call carries the
    // binding, not a literal. An unresolved binding would fail deserialization.
    app.update(|app| app.todos[0].title = "Edited".to_owned());

    let messages = respond(
        &mut instance,
        &call(
            "call-2",
            "renameTodo",
            json!({"id": id, "title": binding(&TodoApp::paths().todos(id).title())}),
        ),
    );

    assert_eq!(app.get().todos[0].title, "Edited");
    let response = messages
        .iter()
        .find_map(|message| match message {
            Message::Agent(AgentToRendererMessage::AgentFunctionResponse(response)) => {
                Some(response)
            }
            _ => None,
        })
        .expect("rename must answer");
    assert!(matches!(
        response.agent_function_response.result(),
        a2ui::FunctionResult::Value(_)
    ));
}

#[test]
fn clearing_completed_keeps_active_tasks() {
    let (mut instance, app) = surface();
    respond(
        &mut instance,
        &call("call-1", "addTodo", json!({"title": "Active"})),
    );
    respond(
        &mut instance,
        &call("call-2", "addTodo", json!({"title": "Done"})),
    );
    let done = app
        .get()
        .todos
        .iter()
        .find(|todo| todo.title == "Done")
        .expect("second task")
        .id;
    respond(
        &mut instance,
        &call("call-3", "toggleTodo", json!({"id": done})),
    );

    let messages = respond(&mut instance, &call("call-4", "clearCompleted", json!({})));

    let state = app.get();
    let titles = state
        .todos
        .iter()
        .map(|todo| todo.title.as_str())
        .collect::<Vec<_>>();
    assert_eq!(titles, ["Active"]);
    assert!(messages.iter().any(|message| matches!(
        message,
        Message::Agent(AgentToRendererMessage::AgentFunctionResponse(_))
    )));
}

#[test]
fn an_unknown_function_reports_an_error() {
    let (mut instance, _app) = surface();

    let messages = respond(&mut instance, &call("call-9", "nope", json!({})));

    let response = messages
        .iter()
        .find_map(|message| match message {
            Message::Agent(AgentToRendererMessage::AgentFunctionResponse(response)) => {
                Some(response)
            }
            _ => None,
        })
        .expect("the call must answer");
    assert!(matches!(
        response.agent_function_response.result(),
        a2ui::FunctionResult::Error(_)
    ));
}

#[test]
fn an_action_event_does_not_change_the_surface() {
    let (mut instance, _app) = surface();

    let messages = respond(
        &mut instance,
        &RendererToAgentMessage::Action(ActionMessage {
            version: ProtocolVersion::V1_0,
            action: ActionEvent {
                name: "noop".to_owned(),
                user_message: None,
                surface_id: SURFACE_ID.to_owned(),
                source_component_id: "root".to_owned(),
                timestamp: "2026-01-01T00:00:00Z".to_owned(),
                context: serde_json::Map::new(),
                metadata: None,
            },
        }),
    );

    assert_eq!(messages, Vec::new());
}
