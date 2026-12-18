//! Integration tests for the reactive browser shell.

use a2ui::{
    AgentToRendererMessage, CallAgentFunction, CallAgentFunctionMessage, FunctionCall,
    ProtocolVersion, RendererToAgentMessage,
};
use futures::executor::block_on;
use reactive_ui_a2ui::A2uiMessage;
use sdui_browser_example::{BrowserApp, SURFACE_ID, ShellInstance, mount};
use sdui_todo::basic::v1;
use serde_json::{Value, json};

fn shell() -> (
    ShellInstance,
    reactive_ui::Signal<BrowserApp>,
    reactive_ui::Signal<sdui_todo::TodoApp>,
) {
    block_on(mount(SURFACE_ID)).expect("shell must mount")
}

fn create_surface(instance: &ShellInstance) -> a2ui::CreateSurfaceMessage {
    match &instance.initial_output().messages[0] {
        A2uiMessage::Agent(AgentToRendererMessage::CreateSurface(surface)) => surface.clone(),
        _ => panic!("expected one createSurface message"),
    }
}

fn data_model(surface: &a2ui::CreateSurfaceMessage) -> Value {
    Value::Object(
        surface
            .create_surface
            .data_model
            .clone()
            .expect("createSurface must carry a data model")
            .0,
    )
}

fn components(surface: &a2ui::CreateSurfaceMessage) -> Vec<Value> {
    surface
        .create_surface
        .components
        .clone()
        .unwrap_or_default()
        .iter()
        .map(|component| Value::Object(component.0.clone()))
        .collect()
}

fn respond(instance: &mut ShellInstance, message: &RendererToAgentMessage) -> Vec<A2uiMessage> {
    block_on(instance.handle_message(message)).expect("message must render")
}

fn call(
    function_call_id: &str,
    catalog_id: &str,
    name: &str,
    args: Value,
) -> RendererToAgentMessage {
    let mut function_call = FunctionCall::new(name).catalog_id(catalog_id);
    if let Value::Object(entries) = args {
        for (name, value) in entries {
            function_call = function_call.arg(name, value);
        }
    }
    RendererToAgentMessage::CallAgentFunction(CallAgentFunctionMessage {
        version: ProtocolVersion::V1_0,
        call_agent_function: CallAgentFunction::new(SURFACE_ID, function_call_id, function_call)
            .expect("call must build"),
    })
}

fn shell_call(function_call_id: &str, name: &str, args: Value) -> RendererToAgentMessage {
    call(
        function_call_id,
        sdui_browser_example::COMMAND_CATALOG_ID,
        name,
        args,
    )
}

fn todo_call(function_call_id: &str, name: &str, args: Value) -> RendererToAgentMessage {
    call(function_call_id, sdui_todo::COMMAND_CATALOG_ID, name, args)
}

fn answered(messages: &[A2uiMessage], function_call_id: &str) -> bool {
    messages.iter().any(|message| {
        matches!(
            message,
            A2uiMessage::Agent(AgentToRendererMessage::AgentFunctionResponse(response))
                if response.agent_function_response.function_call_id() == function_call_id
        )
    })
}

fn failed(messages: &[A2uiMessage], function_call_id: &str) -> bool {
    messages.iter().any(|message| {
        matches!(
            message,
            A2uiMessage::Agent(AgentToRendererMessage::AgentFunctionResponse(response))
                if response.agent_function_response.function_call_id() == function_call_id
                    && matches!(response.agent_function_response.result(), a2ui::FunctionResult::Error(_))
        )
    })
}

fn updated_components(messages: &[A2uiMessage]) -> bool {
    messages.iter().any(|message| {
        matches!(
            message,
            A2uiMessage::Agent(AgentToRendererMessage::UpdateComponents(_))
        )
    })
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one shell scenario covers mount, composition, commands, and snapshots"
)]
fn the_shell_mounts_composition_and_runs_both_catalogs() {
    let (mut instance, app, inline) = shell();
    let surface = create_surface(&instance);
    let mounted = components(&surface);
    let host_catalog_id = surface
        .create_surface
        .catalog_id
        .clone()
        .expect("the surface names a default catalog");

    let root = mounted
        .iter()
        .find(|component| component["id"] == "root")
        .expect("root Container");
    let application_catalog_id = root["@catalogId"]
        .as_str()
        .expect("application catalog ID")
        .to_owned();
    assert_eq!(root["component"], json!("Container"));
    assert_ne!(application_catalog_id, host_catalog_id);

    let hosts: Vec<_> = mounted
        .iter()
        .filter(|component| component["component"] == "ApplicationHost")
        .collect();
    assert_eq!(hosts.len(), 2, "one host per browser instance");
    assert_eq!(hosts[0]["targetSurfaceId"], json!("main"));
    assert_eq!(hosts[0]["application"], json!("todo"));
    let first = BrowserApp::paths().instances("1");
    assert_eq!(
        hosts[0]["session"],
        json!({"@path": first.session().as_str()})
    );
    assert_eq!(
        hosts[0]["online"],
        json!({"@path": first.online().as_str()})
    );
    assert_eq!(
        hosts[0]["backend"],
        json!({"@path": first.backend().as_str()})
    );
    assert_eq!(hosts[0]["statusId"], json!({"@path": first.id().as_str()}));

    // The inline Todo mounts inside the shell surface with its own bindings.
    assert!(
        mounted
            .iter()
            .any(|component| component["component"] == "TextField")
    );
    assert_eq!(
        data_model(&surface),
        json!({
            "draft": "",
            "instances": {
                "1": {
                    "id": "1",
                    "backend": "worker",
                    "session": "browser-example",
                    "online": true,
                    "status": "offline",
                },
                "2": {
                    "id": "2",
                    "backend": "worker",
                    "session": "browser-example",
                    "online": true,
                    "status": "offline",
                },
            },
            "summary": {"remainingText": "0 tasks remaining"},
        })
    );

    let catalogs = sdui_browser_example::catalog_documents();
    for catalog_id in [
        &application_catalog_id,
        &host_catalog_id,
        v1::CATALOG_ID,
        sdui_browser_example::COMMAND_CATALOG_ID,
        sdui_todo::COMMAND_CATALOG_ID,
    ] {
        assert!(
            catalogs
                .iter()
                .any(|catalog| catalog["catalogId"] == json!(catalog_id)),
            "missing catalog {catalog_id}"
        );
    }
    assert_eq!(
        catalogs
            .iter()
            .find(|catalog| catalog["catalogId"] == json!(sdui_todo::COMMAND_CATALOG_ID))
            .expect("todo commands")["functions"]["addTodo"]["returnType"],
        json!("void")
    );

    // Adding an instance mounts one more host row.
    let added = respond(&mut instance, &shell_call("add", "addInstance", json!({})));
    assert!(updated_components(&added), "a row must mount");
    assert!(answered(&added, "add"));
    assert_eq!(app.get().instances.len(), 3);

    // The remote host status report updates one instance only.
    let status = respond(
        &mut instance,
        &shell_call(
            "status",
            "setConnectionStatus",
            json!({
                "id": "1",
                "status": "connected",
                "backend": "websocket",
                "session": "shared",
                "online": false,
            }),
        ),
    );
    assert!(answered(&status, "status"));
    assert_eq!(app.get().instances[0].status, "connected");
    assert_eq!(app.get().instances[0].backend, "websocket");
    assert_eq!(app.get().instances[0].session, "shared");
    assert!(!app.get().instances[0].online);
    assert_eq!(app.get().instances[1].status, "offline");

    // The instance 1 data model follows the report.
    let reported = instance.snapshot().expect("snapshot must render");
    let model = data_model(&create_surface_from(&reported.messages));
    assert_eq!(
        model.pointer(BrowserApp::paths().instances("1").status().as_str()),
        Some(&json!("connected"))
    );

    // The inline Todo runs on the same surface with the shared catalogs.
    let inline_added = respond(
        &mut instance,
        &todo_call("inline-add", "addTodo", json!({"title": "Inline task"})),
    );
    assert!(answered(&inline_added, "inline-add"), "inline add answers");
    assert_eq!(inline.get().todos.len(), 1);
    assert_eq!(inline.get().todos[0].title, "Inline task");

    let snapshot = instance.snapshot().expect("snapshot must render");
    let surface = create_surface_from(&snapshot.messages);
    let model = data_model(&surface);
    assert_eq!(
        model.pointer(BrowserApp::paths().instances("3").id().as_str()),
        Some(&json!("3"))
    );
    assert_eq!(
        model.pointer(BrowserApp::paths().instances("1").status().as_str()),
        Some(&json!("connected"))
    );
    assert_eq!(inline.get().todos.len(), 1);

    // An unknown instance reports an error and changes nothing.
    let missing = respond(
        &mut instance,
        &shell_call("missing", "removeInstance", json!({"id": "9"})),
    );
    assert!(failed(&missing, "missing"));
    assert_eq!(app.get().instances.len(), 3);
}

fn create_surface_from(messages: &[A2uiMessage]) -> a2ui::CreateSurfaceMessage {
    messages
        .iter()
        .find_map(|message| match message {
            A2uiMessage::Agent(AgentToRendererMessage::CreateSurface(surface)) => Some(surface),
            _ => None,
        })
        .expect("one createSurface message")
        .clone()
}
