use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use a2ui::{
    ActionEvent, ActionMessage, AgentToRendererMessage, CallAgentFunction,
    CallAgentFunctionMessage, FunctionCall, FunctionResult, ProtocolVersion,
    RendererToAgentMessage,
};
use futures::executor::block_on;
use sdui::function::CatalogSet;
use sdui_todo::{
    Filter, TodoApp, application,
    basic::{todo, v1},
};
use serde_json::{Map, Value, json};

const TEST_SURFACE_ID: &str = "todo.test";

#[test]
fn initial_json_contains_the_complete_data_driven_view() {
    let (_app, messages) = application()
        .mount(TEST_SURFACE_ID)
        .expect("initial view must be valid");
    let initial = serde_json::to_string(&messages).expect("initial messages must serialize");
    let surface = serde_json::to_value(&messages[0]).expect("initial surface must serialize");
    assert_eq!(surface["createSurface"]["surfaceId"], TEST_SURFACE_ID);

    assert!(initial.matches(r#""@checks""#).count() >= 2);
    assert!(initial.contains(r#""@call":"or""#));
    assert!(initial.contains(r#""@call":"not""#));
    assert!(initial.contains(r#""@call":"required""#));
    assert!(initial.contains(r#""@call":"regex""#));
    assert!(initial.contains(r#""pattern":"\\S""#));
    assert!(initial.contains(r#""@path":"/draft""#));
    assert!(initial.contains(r#""@accessibility""#));
    assert!(initial.contains(r#""hidden""#));
    assert!(initial.contains("${/summary/remaining} ${pluralize("));

    let components = surface["createSurface"]["components"]
        .as_array()
        .expect("surface must contain components");
    assert!(components.iter().any(|component| {
        component.pointer("/children/path").and_then(Value::as_str) == Some("/todos")
            && component.pointer("/children/componentId").is_some()
    }));
}

#[test]
fn add_edit_toggle_and_delete_form_a_complete_state_loop() {
    let mut app = mount();

    let updates = dispatch_add(&mut app, "  Learn A2UI  ");
    assert_eq!(app.state().todos[0].title, "Learn A2UI");
    assert_eq!(app.state().draft, "");
    assert!(updates.iter().all(|message| !matches!(
        message,
        AgentToRendererMessage::UpdateDataModel(message)
            if message.update_data_model.path.is_none()
    )));
    assert!(updates.iter().any(|message| matches!(
        message,
        AgentToRendererMessage::UpdateDataModel(message)
            if message.update_data_model.path.as_deref() == Some("/todos")
                && message.update_data_model.value
                    == json!([{"id": 1, "title": "Learn A2UI", "completed": false}])
    )));

    dispatch_add(&mut app, "Build a todo list");
    dispatch(&mut app, "toggle", json!({"id": 1}));
    assert!(app.state().todos[0].completed);

    dispatch(
        &mut app,
        "save",
        json!({"id": 2, "title": "Ship the todo list"}),
    );
    assert_eq!(app.state().todos[1].title, "Ship the todo list");

    dispatch(&mut app, "delete", json!({"id": 1}));
    assert_eq!(app.state().todos.len(), 1);
    assert_eq!(app.state().todos[0].id, 2);
    assert_eq!(app.state().next_id, 3);
    dispatch_error(&mut app, "toggle", json!({"id": 1}));
    assert!(!app.state().todos[0].completed);
}

#[test]
fn filters_and_clear_completed_preserve_active_tasks() {
    let mut app = mount();
    dispatch_add(&mut app, "Active task");
    dispatch_add(&mut app, "Completed task");
    dispatch(&mut app, "toggle", json!({"id": 2}));

    dispatch(&mut app, "show_completed", json!({}));
    assert_eq!(app.state().filter, Filter::completed());
    dispatch(&mut app, "clear_completed", json!({}));
    assert_eq!(app.state().todos.len(), 1);
    assert_eq!(app.state().todos[0].title, "Active task");
    assert!(!app.state().todos[0].completed);

    dispatch(&mut app, "show_all", json!({}));
    dispatch(&mut app, "toggle", json!({"id": 1}));
    dispatch(&mut app, "show_active", json!({}));
    assert_eq!(app.state().filter, Filter::active());
}

#[test]
fn empty_titles_roll_back_the_transition() {
    let mut app = mount();
    dispatch_add_error(&mut app, "  ");
    assert_eq!(app.state(), &TodoApp::default());

    dispatch_add(&mut app, "Valid");
    let previous = app.state().clone();
    dispatch_error(&mut app, "save", json!({"id": 1, "title": ""}));
    assert_eq!(app.state(), &previous);
}

#[test]
fn todo_template_runs_once_across_actions_failures_snapshots_and_close() {
    let evaluations = Arc::new(AtomicUsize::new(0));
    let template_evaluations = Arc::clone(&evaluations);
    let catalogs =
        CatalogSet::from_json(include_str!("../catalog.json")).expect("Todo command catalog");
    let mut application = sdui::Application::new(v1::CATALOG_ID, TodoApp::default(), move || {
        template_evaluations.fetch_add(1, Ordering::SeqCst);
        TodoApp::view()
    })
    .with_catalogs(catalogs);
    todo::functions::AddTodoFunction::register(&mut application, |state, args| {
        state.add_title(&args.title)
    })
    .expect("addTodo registration");
    let (mut app, _) = application.mount(TEST_SURFACE_ID).unwrap();

    dispatch_add(&mut app, "Static template");
    dispatch_error(&mut app, "save", json!({"id": 1, "title": ""}));
    let snapshot = snapshot(&app);
    assert_eq!(app.state().todos[0].title, "Static template");
    assert!(snapshot["createSurface"]["components"].is_array());
    assert_eq!(evaluations.load(Ordering::SeqCst), 1);
    assert_eq!(
        serde_json::to_value(app.close()).unwrap(),
        json!([{
            "version": "1.0",
            "deleteSurface": {"surfaceId": TEST_SURFACE_ID}
        }])
    );
    assert_eq!(evaluations.load(Ordering::SeqCst), 1);
}

fn dispatch(
    app: &mut sdui::MountedApplication<TodoApp>,
    name: &str,
    context: Value,
) -> Vec<AgentToRendererMessage> {
    let before = snapshot(app);
    let source_component_id = find_event(&before, name)
        .unwrap_or_else(|| panic!("snapshot must contain event {name}"))
        .to_owned();
    let updates = block_on(app.handle(action(&source_component_id, name, context)))
        .unwrap_or_else(|error| panic!("{name} must succeed: {error}"));
    assert!(
        updates
            .iter()
            .all(|message| { !matches!(message, AgentToRendererMessage::UpdateComponents(_)) })
    );
    assert_eq!(
        before["createSurface"]["components"],
        snapshot(app)["createSurface"]["components"]
    );
    updates
}

fn dispatch_add(
    app: &mut sdui::MountedApplication<TodoApp>,
    title: &str,
) -> Vec<AgentToRendererMessage> {
    let before = snapshot(app);
    let messages = block_on(app.handle_message(add_call(title)))
        .expect("addTodo must return standard messages");
    assert_eq!(
        before["createSurface"]["components"],
        snapshot(app)["createSurface"]["components"]
    );
    let (response, updates) = messages.split_last().expect("response follows updates");
    assert!(
        updates
            .iter()
            .all(|message| { matches!(message, AgentToRendererMessage::UpdateDataModel(_)) })
    );
    let AgentToRendererMessage::AgentFunctionResponse(response) = response else {
        panic!("addTodo must end with agentFunctionResponse");
    };
    assert_eq!(
        response.agent_function_response.result(),
        &FunctionResult::Value(Value::Null)
    );
    messages
}

fn dispatch_add_error(app: &mut sdui::MountedApplication<TodoApp>, title: &str) {
    let before = snapshot(app);
    let messages = block_on(app.handle_message(add_call(title)))
        .expect("addTodo failures use standard responses");
    assert_eq!(messages.len(), 1);
    let AgentToRendererMessage::AgentFunctionResponse(response) = &messages[0] else {
        panic!("addTodo failure must not emit data updates");
    };
    assert!(matches!(
        response.agent_function_response.result(),
        FunctionResult::Error(_)
    ));
    assert_eq!(snapshot(app), before);
}

fn add_call(title: &str) -> RendererToAgentMessage {
    RendererToAgentMessage::CallAgentFunction(CallAgentFunctionMessage {
        version: ProtocolVersion::V1_0,
        call_agent_function: CallAgentFunction::new(
            TEST_SURFACE_ID,
            "test-add",
            FunctionCall::new("addTodo")
                .catalog_id(todo::CATALOG_ID)
                .arg("title", title),
        )
        .expect("addTodo call"),
    })
}

fn dispatch_error(app: &mut sdui::MountedApplication<TodoApp>, name: &str, context: Value) {
    let before = snapshot(app);
    let source_component_id = find_event(&before, name)
        .unwrap_or_else(|| panic!("snapshot must contain event {name}"))
        .to_owned();
    block_on(app.handle(action(&source_component_id, name, context)))
        .expect_err("action must fail");
    assert_eq!(
        before["createSurface"]["components"],
        snapshot(app)["createSurface"]["components"]
    );
}

fn snapshot(app: &sdui::MountedApplication<TodoApp>) -> Value {
    serde_json::to_value(app.snapshot()).expect("application snapshot must serialize")
}

fn mount() -> sdui::MountedApplication<TodoApp> {
    let (app, _) = application()
        .mount(TEST_SURFACE_ID)
        .expect("initial view must be valid");
    app
}

fn find_event<'a>(surface: &'a Value, name: &str) -> Option<&'a str> {
    surface["createSurface"]["components"]
        .as_array()?
        .iter()
        .find(|component| {
            component
                .pointer("/action/event/name")
                .and_then(Value::as_str)
                == Some(name)
        })
        .and_then(|component| component["id"].as_str())
}

fn action(source_component_id: &str, name: &str, context: Value) -> ActionMessage {
    ActionMessage {
        version: ProtocolVersion::V1_0,
        action: ActionEvent {
            name: name.to_owned(),
            user_message: None,
            surface_id: TEST_SURFACE_ID.to_owned(),
            source_component_id: source_component_id.to_owned(),
            timestamp: "2026-11-22T00:00:00Z".to_owned(),
            context: match context {
                Value::Object(context) => context,
                _ => Map::new(),
            },
            metadata: None,
        },
    }
}
