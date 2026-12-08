use a2ui::{
    CallAgentFunction, CallAgentFunctionMessage, FunctionCall, ProtocolVersion,
    RendererToAgentMessage,
};
use futures::executor::block_on;
use sdui::APPLICATION_HOST_CATALOG_ID;
use sdui_browser_example::browser_application;
use sdui_todo::basic::v1;
use serde_json::{Value, json};

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one browser scenario covers catalog bootstrap, composition, and commands"
)]
fn rust_shell_declares_inline_and_remote_composition_and_executes_commands() {
    block_on(async {
        let (mut app, initial) = browser_application().mount("shell").expect("shell mount");
        let initial = serde_json::to_value(initial).expect("initial JSON");
        assert_eq!(initial.as_array().expect("initial messages").len(), 1);
        assert_eq!(app.state().instances.len(), 2);
        let components = initial[0]["createSurface"]["components"]
            .as_array()
            .expect("shell components");
        let hosts: Vec<_> = components
            .iter()
            .filter(|component| component["component"] == "ApplicationHost")
            .collect();
        assert_eq!(
            hosts.len(),
            1,
            "the dynamic remote template has one host definition"
        );
        assert_eq!(hosts[0]["application"], json!("todo"));
        assert_eq!(hosts[0]["backend"], json!({ "@path": "backend/0" }));
        assert_eq!(hosts[0]["session"], json!({"@path": "session"}));
        assert_eq!(hosts[0]["online"], json!({"@path": "online"}));
        assert_eq!(hosts[0]["statusId"], json!({"@path": "id"}));
        assert_eq!(hosts[0]["targetSurfaceId"], json!("main"));
        assert_eq!(hosts[0]["statusCall"]["args"]["id"], json!({"@path": "id"}));
        assert_eq!(hosts[0]["@catalogId"], APPLICATION_HOST_CATALOG_ID);

        let root = components
            .iter()
            .find(|component| component["id"] == "root")
            .expect("root Container");
        assert_eq!(root["component"], "Container");
        let application_catalog_id = root["@catalogId"].as_str().expect("application catalog ID");
        assert!(application_catalog_id.starts_with("https://raw.githubusercontent.com/"));
        let basic = components
            .iter()
            .find(|component| component["component"] == "Column")
            .expect("Basic Column");
        assert!(basic.get("@catalogId").is_none());

        let catalogs = app.catalog_documents();
        let application_catalog = catalogs
            .iter()
            .find(|catalog| catalog["catalogId"] == application_catalog_id)
            .expect("application component catalog");
        assert!(application_catalog["components"]["Container"].is_object());
        let functions = application_catalog["functions"].as_object().expect("functions object");
        assert_eq!(functions.len(), 1);
        assert!(functions.contains_key("setTheme"));
        for catalog_id in [v1::CATALOG_ID, APPLICATION_HOST_CATALOG_ID] {
            assert!(
                catalogs
                    .iter()
                    .any(|catalog| catalog["catalogId"] == catalog_id),
                "missing component catalog {catalog_id}"
            );
        }

        let added = app
            .handle_message(call("shell", "add", "addInstance", json!({})))
            .await
            .expect("add instance");
        let added = serde_json::to_value(added).expect("add JSON");
        assert!(
            added
                .as_array()
                .expect("add messages")
                .iter()
                .any(|message| { message["updateDataModel"]["path"] == json!("/instances") })
        );
        assert_eq!(app.state().instances.len(), 3);
        assert_eq!(app.state().instances[2].id, "3");

        let status = app
            .handle_message(call(
                "shell",
                "status",
                "setConnectionStatus",
                json!({
                    "id": "1",
                    "status": "connected",
                    "backend": "websocket",
                    "session": "shared",
                    "online": true
                }),
            ))
            .await
            .expect("status update");
        assert_ne!(status, []);
        assert_eq!(app.state().instances[0].status, "connected");
        assert_eq!(
            app.state().instances[0].backend,
            vec!["websocket".to_owned()]
        );
        assert_eq!(app.state().instances[0].session, "shared");
        assert_eq!(app.state().instances[1].status, "offline");

        let inline_catalog = app
            .catalog_documents()
            .iter()
            .find(|document| {
                document["catalogId"]
                    .as_str()
                    .is_some_and(|id| id.starts_with("todo:commands:inline_"))
            })
            .expect("inline Todo catalog")["catalogId"]
            .as_str()
            .expect("inline catalog ID")
            .to_owned();
        app.handle_message(call_catalog(
            "shell",
            "inline-add",
            &inline_catalog,
            "addTodo",
            json!({"title": "Inline task"}),
        ))
        .await
        .expect("inline Todo command");
        assert_eq!(app.state().inline_todo.todos.len(), 1);
        assert_eq!(app.state().inline_todo.todos[0].title, "Inline task");
        assert_eq!(app.state().instances.len(), 3);

        let snapshot = serde_json::to_value(app.snapshot()).expect("snapshot JSON");
        assert_eq!(snapshot.as_array().expect("snapshot messages").len(), 1);
        assert_eq!(
            snapshot[0]["createSurface"]["dataModel"]["instances"]
                .as_array()
                .expect("snapshot instances")
                .len(),
            3
        );
        assert_eq!(
            snapshot[0]["createSurface"]["dataModel"]["inlineTodo"]["todos"][0]["title"],
            json!("Inline task")
        );
    });
}

fn call(
    surface_id: &str,
    function_call_id: &str,
    name: &str,
    args: Value,
) -> RendererToAgentMessage {
    call_catalog(surface_id, function_call_id, "browser:commands", name, args)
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
        panic!("arguments must be an object");
    };
    for (name, value) in args {
        function = function.arg(name, value);
    }
    RendererToAgentMessage::CallAgentFunction(CallAgentFunctionMessage {
        version: ProtocolVersion::V1_0,
        call_agent_function: CallAgentFunction::new(surface_id, function_call_id, function)
            .expect("browser command"),
    })
}
