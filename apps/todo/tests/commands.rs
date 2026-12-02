use a2ui::{
    AgentToRendererMessage, CallAgentFunction, CallAgentFunctionMessage, FunctionCall,
    FunctionResult, ProtocolVersion, RendererToAgentMessage,
};
use futures::executor::block_on;
use sdui_todo::{TodoApp, application, basic::todo};
use serde_json::{Value, json};

const SURFACE_ID: &str = "todo.commands";

#[test]
fn direct_and_fallback_add_todo_calls_share_one_command_contract() {
    let (mut app, _) = application().mount(SURFACE_ID).expect("mount Todo");
    let messages = block_on(
        app.handle_message(call(
            "direct-add",
            FunctionCall::new("addTodo")
                .catalog_id(todo::CATALOG_ID)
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
        serde_json::to_value(FunctionCall::from(todo::functions::add_todo(
            TodoApp::paths().draft(),
        )))
        .expect("generated addTodo view call")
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
    serde_json::to_value(app.snapshot()).expect("snapshot JSON")
}
