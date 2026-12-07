use a2ui::{
    AgentToRendererMessage, CallAgentFunction, CallAgentFunctionMessage, FunctionCall,
    FunctionResult, ProtocolVersion, RendererToAgentMessage,
};
use futures::executor::block_on;
use sdui::function::{Catalog, CatalogSet};
use sdui_todo::{COMMAND_CATALOG_ID, TodoApp, application, basic::v1};
use serde_json::{Value, json};

const SURFACE_ID: &str = "todo.commands";

#[test]
fn direct_and_fallback_add_todo_calls_share_one_command_contract() {
    let (mut app, _) = application().mount(SURFACE_ID).expect("mount Todo");
    let messages = block_on(
        app.handle_message(call(
            "direct-add",
            FunctionCall::new("addTodo")
                .catalog_id(COMMAND_CATALOG_ID)
                .arg("title", "  Direct task  "),
        )),
    )
    .expect("direct addTodo returns standard messages");

    assert_eq!(app.state().todos.len(), 1);
    assert_eq!(app.state().todos[0].title, "Direct task");
    assert_eq!(app.state().draft, "");
    assert_success_after_updates(&messages, "direct-add");
    assert_eq!(
        snapshot(&app)["createSurface"]["dataModel"]["todos"],
        json!([{"id": 1, "title": "Direct task", "completed": false}])
    );

    let initial = snapshot(&app);
    let fallback_action = initial["createSurface"]["components"]
        .as_array()
        .expect("Todo components")
        .iter()
        .find(|component| {
            component
                .pointer("/action/functionCall/@call")
                .and_then(Value::as_str)
                == Some("addTodo")
        })
        .and_then(|component| component.pointer("/action/functionCall"))
        .expect("fallback addTodo function call")
        .clone();
    assert_eq!(
        fallback_action,
        json!({
            "@call": "addTodo",
            "catalogId": COMMAND_CATALOG_ID,
            "args": {"title": {"@path": "/draft"}}
        })
    );
    let mut resolved_action = fallback_action;
    resolved_action["args"]["title"] = json!("  Fallback task  ");
    let fallback_call: FunctionCall =
        serde_json::from_value(resolved_action).expect("fallback FunctionCall");
    let messages = block_on(app.handle_message(call("fallback-add", fallback_call)))
        .expect("fallback addTodo returns standard messages");

    assert_eq!(app.state().todos.len(), 2);
    assert_eq!(app.state().todos[1].title, "Fallback task");
    assert_success_after_updates(&messages, "fallback-add");
}

#[test]
fn rename_todo_uses_standard_arguments_and_relative_fallback_bindings() {
    let (mut app, _) = application().mount(SURFACE_ID).expect("mount Todo");
    let messages = block_on(
        app.handle_message(call(
            "add-for-rename",
            FunctionCall::new("addTodo")
                .catalog_id(COMMAND_CATALOG_ID)
                .arg("title", "Original"),
        )),
    )
    .expect("addTodo returns standard messages");
    assert_success_after_updates(&messages, "add-for-rename");

    let before = snapshot(&app);
    let expected_fallback = json!({
        "@call": "renameTodo",
        "catalogId": COMMAND_CATALOG_ID,
        "args": {"id": {"@path": "id"}, "title": {"@path": "title"}}
    });
    assert!(
        before["createSurface"]["components"]
            .as_array()
            .expect("Todo components")
            .iter()
            .any(|component| component.pointer("/action/functionCall") == Some(&expected_fallback))
    );

    let messages = block_on(
        app.handle_message(call(
            "rename",
            FunctionCall::new("renameTodo")
                .catalog_id(COMMAND_CATALOG_ID)
                .arg("id", 1)
                .arg("title", "  Renamed task  "),
        )),
    )
    .expect("renameTodo returns standard messages");
    assert_success_after_updates(&messages, "rename");
    assert_eq!(app.state().todos[0].title, "Renamed task");

    let previous = snapshot(&app);
    let messages = block_on(
        app.handle_message(call(
            "stale-rename",
            FunctionCall::new("renameTodo")
                .catalog_id(COMMAND_CATALOG_ID)
                .arg("id", 99)
                .arg("title", "Stale"),
        )),
    )
    .expect("stale rename returns a standard error");
    assert_eq!(messages.len(), 1);
    assert!(matches!(
        messages[0],
        AgentToRendererMessage::AgentFunctionResponse(_)
    ));
    assert_eq!(snapshot(&app), previous);
}

#[test]
fn toggle_todo_completes_reopens_and_rejects_invalid_ids_atomically() {
    let (mut app, _) = application().mount(SURFACE_ID).expect("mount Todo");
    let messages = block_on(
        app.handle_message(call(
            "add-for-toggle",
            FunctionCall::new("addTodo")
                .catalog_id(COMMAND_CATALOG_ID)
                .arg("title", "Toggle me"),
        )),
    )
    .expect("addTodo returns standard messages");
    assert_success_after_updates(&messages, "add-for-toggle");

    let expected_fallback = json!({
        "@call": "toggleTodo",
        "catalogId": COMMAND_CATALOG_ID,
        "args": {"id": {"@path": "id"}}
    });
    assert_eq!(
        snapshot(&app)["createSurface"]["components"]
            .as_array()
            .expect("Todo components")
            .iter()
            .filter(
                |component| component.pointer("/action/functionCall") == Some(&expected_fallback)
            )
            .count(),
        2,
        "Complete and Reopen share one command with relative item scope"
    );

    for (id, completed) in [("complete", true), ("reopen", false)] {
        let messages = block_on(
            app.handle_message(call(
                id,
                FunctionCall::new("toggleTodo")
                    .catalog_id(COMMAND_CATALOG_ID)
                    .arg("id", 1),
            )),
        )
        .expect("toggleTodo returns standard messages");
        assert_success_after_updates(&messages, id);
        assert_eq!(app.state().todos[0].completed, completed);
    }

    for (index, id) in [json!(-1), json!(1.5), json!(99)].into_iter().enumerate() {
        let call_id = format!("invalid-toggle-{index}");
        let previous = snapshot(&app);
        let messages = block_on(
            app.handle_message(call(
                &call_id,
                FunctionCall::new("toggleTodo")
                    .catalog_id(COMMAND_CATALOG_ID)
                    .arg("id", id),
            )),
        )
        .expect("invalid toggle returns a standard error");
        assert_eq!(messages.len(), 1);
        let AgentToRendererMessage::AgentFunctionResponse(response) = &messages[0] else {
            panic!("invalid toggle must not emit data updates");
        };
        assert_eq!(response.agent_function_response.function_call_id(), call_id);
        assert!(matches!(
            response.agent_function_response.result(),
            FunctionResult::Error(_)
        ));
        assert_eq!(snapshot(&app), previous);
    }
}

#[test]
fn delete_todo_removes_only_the_selected_item() {
    let (mut app, _) = application().mount(SURFACE_ID).expect("mount Todo");
    for (id, title) in [("add-first", "First"), ("add-second", "Second")] {
        let messages = block_on(
            app.handle_message(call(
                id,
                FunctionCall::new("addTodo")
                    .catalog_id(COMMAND_CATALOG_ID)
                    .arg("title", title),
            )),
        )
        .expect("addTodo returns standard messages");
        assert_success_after_updates(&messages, id);
    }

    let expected_fallback = json!({
        "@call": "deleteTodo",
        "catalogId": COMMAND_CATALOG_ID,
        "args": {"id": {"@path": "id"}}
    });
    assert!(
        snapshot(&app)["createSurface"]["components"]
            .as_array()
            .expect("Todo components")
            .iter()
            .any(|component| component.pointer("/action/functionCall") == Some(&expected_fallback))
    );

    let messages = block_on(
        app.handle_message(call(
            "delete",
            FunctionCall::new("deleteTodo")
                .catalog_id(COMMAND_CATALOG_ID)
                .arg("id", 1),
        )),
    )
    .expect("deleteTodo returns standard messages");
    assert_success_after_updates(&messages, "delete");
    assert_eq!(app.state().todos.len(), 1);
    assert_eq!(app.state().todos[0].id, 2);

    let previous = snapshot(&app);
    let messages = block_on(
        app.handle_message(call(
            "stale-delete",
            FunctionCall::new("deleteTodo")
                .catalog_id(COMMAND_CATALOG_ID)
                .arg("id", 1),
        )),
    )
    .expect("stale delete returns a standard error");
    assert_eq!(messages.len(), 1);
    assert_eq!(snapshot(&app), previous);
}

#[test]
fn set_filter_uses_generated_enum_arguments_for_every_fallback_control() {
    let (mut app, _) = application().mount(SURFACE_ID).expect("mount Todo");
    let components = snapshot(&app);
    for filter in ["all", "active", "completed"] {
        let expected_fallback = json!({
            "@call": "setFilter",
            "catalogId": COMMAND_CATALOG_ID,
            "args": {"filter": filter}
        });
        assert!(
            components["createSurface"]["components"]
                .as_array()
                .expect("Todo components")
                .iter()
                .any(|component| component.pointer("/action/functionCall")
                    == Some(&expected_fallback))
        );
    }

    for (filter, expected) in [
        ("active", sdui_todo::Filter::active()),
        ("completed", sdui_todo::Filter::completed()),
        ("all", sdui_todo::Filter::all()),
    ] {
        let id = format!("filter-{filter}");
        let messages = block_on(
            app.handle_message(call(
                &id,
                FunctionCall::new("setFilter")
                    .catalog_id(COMMAND_CATALOG_ID)
                    .arg("filter", filter),
            )),
        )
        .expect("setFilter returns standard messages");
        assert!(matches!(
            messages.last(),
            Some(AgentToRendererMessage::AgentFunctionResponse(_))
        ));
        assert_eq!(app.state().filter, expected);
    }

    let previous = snapshot(&app);
    let messages = block_on(
        app.handle_message(call(
            "invalid-filter",
            FunctionCall::new("setFilter")
                .catalog_id(COMMAND_CATALOG_ID)
                .arg("filter", "other"),
        )),
    )
    .expect("invalid filter returns a standard error");
    assert_eq!(messages.len(), 1);
    assert_eq!(snapshot(&app), previous);
}

#[test]
fn clear_completed_preserves_active_todos_and_emits_standard_success() {
    let (mut app, _) = application().mount(SURFACE_ID).expect("mount Todo");
    for (id, title) in [("add-active", "Active"), ("add-done", "Done")] {
        let messages = block_on(
            app.handle_message(call(
                id,
                FunctionCall::new("addTodo")
                    .catalog_id(COMMAND_CATALOG_ID)
                    .arg("title", title),
            )),
        )
        .expect("addTodo returns standard messages");
        assert_success_after_updates(&messages, id);
    }
    let messages = block_on(
        app.handle_message(call(
            "complete-second",
            FunctionCall::new("toggleTodo")
                .catalog_id(COMMAND_CATALOG_ID)
                .arg("id", 2),
        )),
    )
    .expect("toggleTodo returns standard messages");
    assert_success_after_updates(&messages, "complete-second");

    let expected_fallback = json!({
        "@call": "clearCompleted",
        "catalogId": COMMAND_CATALOG_ID
    });
    assert!(
        snapshot(&app)["createSurface"]["components"]
            .as_array()
            .expect("Todo components")
            .iter()
            .any(|component| component.pointer("/action/functionCall") == Some(&expected_fallback))
    );

    let messages = block_on(app.handle_message(call(
        "clear-completed",
        FunctionCall::new("clearCompleted").catalog_id(COMMAND_CATALOG_ID),
    )))
    .expect("clearCompleted returns standard messages");
    assert_success_after_updates(&messages, "clear-completed");
    assert_eq!(app.state().todos.len(), 1);
    assert_eq!(app.state().todos[0].title, "Active");
    assert!(!app.state().todos[0].completed);

    let previous = snapshot(&app);
    let messages = block_on(
        app.handle_message(call(
            "clear-with-argument",
            FunctionCall::new("clearCompleted")
                .catalog_id(COMMAND_CATALOG_ID)
                .arg("unexpected", true),
        )),
    )
    .expect("invalid clearCompleted returns a standard error");
    assert_eq!(messages.len(), 1);
    let AgentToRendererMessage::AgentFunctionResponse(response) = &messages[0] else {
        panic!("invalid clearCompleted must not emit updates");
    };
    assert!(matches!(
        response.agent_function_response.result(),
        FunctionResult::Error(_)
    ));
    assert_eq!(snapshot(&app), previous);
}

#[test]
fn mounted_runtime_exposes_a_valid_standard_catalog() {
    let (application, _) = application().mount("main").expect("mount");
    let documents = application.catalog_documents();
    assert_eq!(documents.len(), 2);
    let catalogs = CatalogSet::new(
        documents
            .iter()
            .map(|document| Catalog::from_value(document.clone()).expect("catalog validation")),
    )
    .expect("catalog set");
    assert!(catalogs.get(v1::CATALOG_ID).is_some());
    let catalog = catalogs
        .get(COMMAND_CATALOG_ID)
        .expect("Todo command catalog");
    for name in [
        "addTodo",
        "renameTodo",
        "toggleTodo",
        "deleteTodo",
        "setFilter",
        "clearCompleted",
    ] {
        assert!(catalog.function(name).is_some(), "missing {name}");
    }
}

fn call(id: &str, function_call: FunctionCall) -> RendererToAgentMessage {
    RendererToAgentMessage::CallAgentFunction(CallAgentFunctionMessage {
        version: ProtocolVersion::V1_0,
        call_agent_function: CallAgentFunction::new(SURFACE_ID, id, function_call)
            .expect("call has an explicit catalog"),
    })
}

fn assert_success_after_updates(messages: &[AgentToRendererMessage], id: &str) {
    assert!(messages.len() > 1);
    let (response, updates) = messages.split_last().expect("response is last");
    assert!(updates.iter().all(|message| {
        matches!(message, AgentToRendererMessage::UpdateDataModel(message)
            if message.update_data_model.surface_id == SURFACE_ID)
    }));
    let AgentToRendererMessage::AgentFunctionResponse(response) = response else {
        panic!("agentFunctionResponse must follow all data updates");
    };
    assert_eq!(response.agent_function_response.function_call_id(), id);
    assert_eq!(
        response.agent_function_response.result(),
        &FunctionResult::Value(Value::Null)
    );
}

fn snapshot(app: &sdui::MountedApplication<TodoApp>) -> Value {
    serde_json::to_value(app.snapshot().into_iter().next().expect("root snapshot"))
        .expect("snapshot JSON")
}
