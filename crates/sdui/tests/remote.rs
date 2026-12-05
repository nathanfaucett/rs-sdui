#![cfg(feature = "function")]

use a2ui::{
    CallAgentFunction, CallAgentFunctionMessage, FunctionCall, ProtocolVersion,
    RendererToAgentMessage,
};
use futures::executor::block_on;
use sdui::{A2uiData, Application, CatalogDefinition, Command, RemoteApplication};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(A2uiData, Serialize)]
struct Parent {
    backend: String,
    session: String,
    online: bool,
    status: String,
}

const COMMANDS: CatalogDefinition = CatalogDefinition::new("remote:commands", "Remote commands");

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct SetStatus {
    status: String,
}

#[test]
fn remote_embed_declares_typed_configuration_and_standard_status_calls() {
    block_on(async {
        let application = Application::new(
            "parent:components",
            Parent {
                backend: "worker".to_owned(),
                session: "shared".to_owned(),
                online: true,
                status: "offline".to_owned(),
            },
            |scope| {
                let paths = scope.paths();
                let status = SetStatus::handler(|_state: &Parent, args: SetStatus| Parent {
                    backend: "worker".to_owned(),
                    session: "shared".to_owned(),
                    online: true,
                    status: args.status,
                });
                RemoteApplication::new("todo", paths.backend())
                    .session(paths.session())
                    .online(paths.online())
                    .on_status(status.call(""))
                    .embed("main")
            },
        );
        let (mut app, initial) = application
            .mount("parent")
            .expect("remote declaration mount");
        let initial = serde_json::to_value(initial).expect("initial JSON");
        assert_eq!(initial.as_array().expect("initial messages").len(), 1);
        let host = &initial[0]["createSurface"]["components"][0];
        assert_eq!(host["component"], json!("ApplicationHost"));
        assert_eq!(host["application"], json!("todo"));
        assert_eq!(host["backend"], json!({"@path": "/backend"}));
        assert_eq!(host["session"], json!({"@path": "/session"}));
        assert_eq!(host["online"], json!({"@path": "/online"}));
        assert_eq!(host["targetSurfaceId"], json!("main"));
        assert_eq!(
            host["statusCall"],
            json!({
                "@call": "setStatus",
                "catalogId": "remote:commands",
                "args": {"status": ""}
            })
        );

        let updates = app
            .handle_message(RendererToAgentMessage::CallAgentFunction(
                CallAgentFunctionMessage {
                    version: ProtocolVersion::V1_0,
                    call_agent_function: CallAgentFunction::new(
                        "parent",
                        "status-call",
                        FunctionCall::new("setStatus")
                            .catalog_id(COMMANDS.id())
                            .arg("status", "connected"),
                    )
                    .expect("status command"),
                },
            ))
            .await
            .expect("status update");
        let updates = serde_json::to_value(updates).expect("status update JSON");
        assert!(
            updates
                .as_array()
                .expect("status updates")
                .iter()
                .any(|message| {
                    message["updateDataModel"]
                        == json!({"surfaceId": "parent", "path": "/status", "value": "connected"})
                })
        );
        assert!(
            updates
                .as_array()
                .expect("status updates")
                .last()
                .is_some_and(|message| {
                    message["agentFunctionResponse"]["functionCallId"] == json!("status-call")
                })
        );
    });
}
