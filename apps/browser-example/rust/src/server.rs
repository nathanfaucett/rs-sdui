use std::{collections::HashMap, io, net::SocketAddr, sync::Arc};

use a2ui::{AgentToRendererMessage, RendererToAgentMessage};
use form_urlencoded::parse as parse_query;
use futures::{SinkExt, StreamExt, stream::SplitSink};
use reactive_ui_a2ui::A2uiMessage;
use tokio::{
    net::{TcpListener, TcpStream},
    sync::{Mutex, broadcast},
};
use tokio_tungstenite::{
    WebSocketStream, accept_hdr_async,
    tungstenite::{
        Message,
        handshake::server::{Request, Response},
        http::Uri,
        protocol::{CloseFrame, frame::coding::CloseCode},
    },
};

use sdui_todo::TodoInstance;

const SURFACE_ID: &str = "main";

struct Session {
    application: TodoInstance,
    updates: broadcast::Sender<AgentToRendererMessage>,
}

impl Session {
    async fn new() -> io::Result<Self> {
        let (application, _app) = sdui_todo::mount(SURFACE_ID)
            .await
            .map_err(io::Error::other)?;
        let (updates, _) = broadcast::channel(256);
        Ok(Self {
            application,
            updates,
        })
    }

    fn catalog_documents() -> Vec<serde_json::Value> {
        sdui_todo::catalog_documents()
    }

    fn snapshot(&self) -> io::Result<Vec<AgentToRendererMessage>> {
        let snapshot = self.application.snapshot().map_err(io::Error::other)?;
        Ok(agent_messages(snapshot.messages))
    }

    async fn handle_message(
        &mut self,
        message: RendererToAgentMessage,
    ) -> io::Result<Vec<AgentToRendererMessage>> {
        let messages = self
            .application
            .handle_message(&message)
            .await
            .map_err(io::Error::other)?;
        Ok(agent_messages(messages))
    }
}

/// Keeps only the messages a renderer accepts.
fn agent_messages(messages: Vec<A2uiMessage>) -> Vec<AgentToRendererMessage> {
    messages
        .into_iter()
        .filter_map(|message| match message {
            A2uiMessage::Agent(message) => Some(message),
            A2uiMessage::Renderer(_) => None,
        })
        .collect()
}

type SharedSession = Arc<Mutex<Session>>;
type Sessions = Arc<Mutex<HashMap<String, SharedSession>>>;
type Outbound = SplitSink<WebSocketStream<TcpStream>, Message>;

/// Runs the example WebSocket application server.
///
/// # Errors
///
/// Returns an error if the address cannot be bound or accepting a connection fails.
pub async fn run(address: SocketAddr) -> io::Result<()> {
    let listener = TcpListener::bind(address).await?;
    println!("A2UI WebSocket server: ws://{}/ws", listener.local_addr()?);
    serve(listener).await
}

/// Serves standard A2UI messages on an existing Tokio listener.
///
/// # Errors
///
/// Returns an error if accepting a connection fails. Individual connection errors
/// are logged and do not stop other sessions.
pub async fn serve(listener: TcpListener) -> io::Result<()> {
    let sessions = Sessions::default();
    loop {
        let (stream, peer) = listener.accept().await?;
        let sessions = Arc::clone(&sessions);
        tokio::spawn(async move {
            if let Err(error) = handle_connection(stream, sessions).await {
                eprintln!("A2UI WebSocket connection {peer} ended: {error}");
            }
        });
    }
}

#[allow(
    clippy::result_large_err,
    reason = "the tungstenite handshake callback requires its standard error response type"
)]
async fn handle_connection(stream: TcpStream, sessions: Sessions) -> io::Result<()> {
    let mut requested_session = None;
    let socket = accept_hdr_async(stream, |request: &Request, response: Response| {
        requested_session = parse_session_id(request.uri());
        Ok(response)
    })
    .await
    .map_err(io::Error::other)?;

    let Some(session_id) = requested_session else {
        let mut socket = socket;
        socket
            .send(Message::Close(Some(CloseFrame {
                code: CloseCode::Policy,
                reason: "expected /ws?session=<id>".into(),
            })))
            .await
            .map_err(io::Error::other)?;
        return Ok(());
    };
    let session = get_session(&sessions, session_id).await?;
    handle_socket(socket, session).await
}

async fn get_session(sessions: &Sessions, id: String) -> io::Result<SharedSession> {
    let mut sessions = sessions.lock().await;
    if let Some(session) = sessions.get(&id) {
        return Ok(Arc::clone(session));
    }

    let session = Arc::new(Mutex::new(Session::new().await?));
    sessions.insert(id, Arc::clone(&session));
    drop(sessions);
    Ok(session)
}

async fn handle_socket(
    socket: WebSocketStream<TcpStream>,
    session: SharedSession,
) -> io::Result<()> {
    let (mut outbound, mut inbound) = socket.split();
    let (catalogs, snapshot, mut updates) = {
        let session = session.lock().await;
        let updates = session.updates.subscribe();
        let catalogs = Session::catalog_documents();
        let snapshot = session.snapshot()?;
        drop(session);
        (catalogs, snapshot, updates)
    };
    send_catalogs(&mut outbound, &catalogs).await?;
    for message in snapshot {
        send(&mut outbound, &message).await?;
    }

    loop {
        tokio::select! {
            incoming = inbound.next() => {
                let Some(incoming) = incoming else { break };
                let incoming = incoming.map_err(io::Error::other)?;
                match incoming {
                    Message::Text(text) => {
                        let message = match serde_json::from_str::<RendererToAgentMessage>(text.as_str()) {
                            Ok(message) => message,
                            Err(error) => {
                                eprintln!("A2UI WebSocket rejected invalid JSON: {error}");
                                continue;
                            }
                        };

                        let mut session = session.lock().await;
                        match session.handle_message(message).await {
                            Ok(messages) => {
                                for message in messages {
                                    let _ = session.updates.send(message);
                                }
                            }
                            Err(error) => eprintln!("A2UI WebSocket message failed: {error}"),
                        }
                        drop(session);
                    }
                    Message::Close(_) => break,
                    _ => {}
                }
            }
            update = updates.recv() => {
                match update {
                    Ok(message) => send(&mut outbound, &message).await?,
                    Err(broadcast::error::RecvError::Lagged(count)) => {
                        eprintln!("A2UI WebSocket client missed {count} messages; reconnect for a snapshot");
                        outbound
                            .send(Message::Close(Some(CloseFrame {
                                code: CloseCode::Policy,
                                reason: "message replay limit exceeded; reconnect for a snapshot".into(),
                            })))
                            .await
                            .map_err(io::Error::other)?;
                        break;
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    }
    Ok(())
}

async fn send_catalogs(outbound: &mut Outbound, catalogs: &[serde_json::Value]) -> io::Result<()> {
    let json = serde_json::to_string(catalogs).map_err(io::Error::other)?;
    outbound
        .send(Message::Text(json.into()))
        .await
        .map_err(io::Error::other)
}

async fn send(outbound: &mut Outbound, message: &AgentToRendererMessage) -> io::Result<()> {
    let json = serde_json::to_string(message).map_err(io::Error::other)?;
    outbound
        .send(Message::Text(json.into()))
        .await
        .map_err(io::Error::other)
}

fn parse_session_id(uri: &Uri) -> Option<String> {
    if uri.path() != "/ws" {
        return None;
    }
    let mut values = parse_query(uri.query()?.as_bytes())
        .filter(|(name, _)| name == "session")
        .map(|(_, value)| value);
    let id = values.next()?.into_owned();
    if values.next().is_some()
        || id.is_empty()
        || id.len() > 128
        || id.chars().any(char::is_control)
    {
        return None;
    }
    Some(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sdui_todo::basic::v1;
    use serde_json::{Value, json};
    use tokio::time::{Duration, timeout};

    #[tokio::test]
    #[allow(
        clippy::too_many_lines,
        reason = "one end-to-end session scenario verifies ordered native wire behavior"
    )]
    async fn websocket_sessions_execute_commands_and_preserve_existing_behavior() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind test server");
        let address = listener.local_addr().expect("test server address");
        let server = tokio::spawn(serve(listener));

        let mut first = connect(address, "native-commands").await;
        let mut second = connect(address, "native-commands").await;
        let catalogs = receive(&mut first).await;
        let catalog_list = catalogs.as_array().expect("catalog list");
        let commands = catalog_list
            .iter()
            .find(|catalog| catalog["catalogId"] == "todo:commands")
            .expect("Todo commands catalog");
        assert!(commands["functions"]["addTodo"].is_object());
        assert!(
            catalog_list
                .iter()
                .any(|catalog| catalog["catalogId"] == v1::CATALOG_ID)
        );
        assert_eq!(receive(&mut second).await, catalogs);
        let initial = receive(&mut first).await;
        assert_eq!(receive(&mut second).await, initial);
        let add_action = initial["createSurface"]["components"]
            .as_array()
            .expect("components")
            .iter()
            .find(|component| {
                component
                    .pointer("/action/functionCall/@call")
                    .and_then(Value::as_str)
                    == Some("addTodo")
            })
            .and_then(|component| component.pointer("/action/functionCall"))
            .expect("fallback addTodo")
            .clone();
        assert_eq!(add_action["catalogId"], "todo:commands");
        assert_eq!(add_action["args"]["title"], json!({"@path": "/draft"}));

        send(
            &mut first,
            &json!({
                "version": "1.0",
                "callAgentFunction": {
                    "surfaceId": "main",
                    "functionCallId": "fallback-add",
                    "callFunction": {
                        "@call": "addTodo",
                        "catalogId": "todo:commands",
                        "args": {"title": "  Native fallback  "}
                    }
                }
            }),
        )
        .await;
        let fallback = receive_response(&mut first, "fallback-add").await;
        assert_eq!(
            receive_response(&mut second, "fallback-add").await,
            fallback
        );
        assert_success(&fallback, "fallback-add");

        send(
            &mut first,
            &add_todo("direct-add", "  Native direct  ", "main"),
        )
        .await;
        let direct = receive_response(&mut first, "direct-add").await;
        assert_eq!(receive_response(&mut second, "direct-add").await, direct);
        assert_success(&direct, "direct-add");

        for (id, name, args) in [
            (
                "rename",
                "renameTodo",
                json!({"id": 2, "title": "Native renamed"}),
            ),
            ("toggle", "toggleTodo", json!({"id": 1})),
            (
                "add-for-delete",
                "addTodo",
                json!({"title": "Native delete"}),
            ),
            (
                "filter-completed",
                "setFilter",
                json!({"filter": "completed"}),
            ),
            ("clear-completed", "clearCompleted", json!({})),
            ("filter-active", "setFilter", json!({"filter": "active"})),
            ("delete", "deleteTodo", json!({"id": 3})),
        ] {
            send(&mut first, &todo_command(id, name, &args, "main")).await;
            let messages = receive_response(&mut first, id).await;
            assert_eq!(receive_response(&mut second, id).await, messages);
            assert_success(&messages, id);
        }

        let mut late = connect(address, "native-commands").await;
        assert_eq!(receive(&mut late).await, catalogs);
        let late_snapshot = receive(&mut late).await;
        let snapshot_model = late_snapshot["createSurface"]["dataModel"].clone();
        // The snapshot replays the live tree: the renamed task, the empty draft,
        // and the summary the view binds to.
        assert_eq!(
            snapshot_model.pointer("/todos/2/title"),
            Some(&json!("Native renamed"))
        );
        assert_eq!(snapshot_model.pointer("/draft"), Some(&json!("")));
        assert_eq!(
            snapshot_model.pointer("/summary/remainingText"),
            Some(&json!("1 task remaining"))
        );
        assert!(
            late_snapshot["createSurface"]["components"]
                .as_array()
                .expect("components")
                .iter()
                .any(|component| {
                    component["component"] == "TextField"
                        && component["label"] == json!("Title")
                        && component["value"] == json!({"@path": "/todos/2/title"})
                }),
            "the live task card is mounted"
        );
        assert!(late_snapshot.get("agentFunctionResponse").is_none());
        let unchanged_model = snapshot_model;

        for (id, call, code) in [
            (
                "missing-title",
                json!({"@call": "addTodo", "catalogId": "todo:commands", "args": {}}),
                "INVALID_FUNCTION_CALL",
            ),
            (
                "empty-title",
                json!({"@call": "addTodo", "catalogId": "todo:commands", "args": {"title": "  "}}),
                "EXECUTION_ERROR",
            ),
            (
                "unknown-function",
                json!({"@call": "missing", "catalogId": "todo:commands", "args": {}}),
                "UNKNOWN_FUNCTION",
            ),
        ] {
            send(
                &mut first,
                &json!({
                    "version": "1.0",
                    "callAgentFunction": {
                        "surfaceId": "main",
                        "functionCallId": id,
                        "callFunction": call
                    }
                }),
            )
            .await;
            let error = receive_response(&mut first, id).await;
            assert_eq!(receive_response(&mut second, id).await, error);
            assert_error(&error, id, code);
        }
        send(&mut first, &add_todo("wrong-surface", "Other", "other")).await;
        let error = receive_response(&mut first, "wrong-surface").await;
        assert_eq!(receive_response(&mut second, "wrong-surface").await, error);
        assert_error(&error, "wrong-surface", "INVALID_FUNCTION_CALL");

        send(
            &mut first,
            &json!({
                "version": "1.0",
                "rendererFunctionResponse": {"functionCallId": "stale", "value": null}
            }),
        )
        .await;
        send(
            &mut first,
            &json!({
                "version": "1.0",
                "error": {
                    "code": "EXPRESSION_ERROR",
                    "message": "stale renderer error",
                    "functionCallId": "stale"
                }
            }),
        )
        .await;
        assert!(
            timeout(Duration::from_millis(50), first.next())
                .await
                .is_err(),
            "stale responses and errors must not broadcast new messages"
        );

        let mut final_client = connect(address, "native-commands").await;
        assert_eq!(receive(&mut final_client).await, catalogs);
        assert_eq!(
            receive(&mut final_client).await["createSurface"]["dataModel"],
            unchanged_model
        );

        let mut independent = connect(address, "native-independent").await;
        assert_eq!(receive(&mut independent).await, catalogs);
        let independent_snapshot = receive(&mut independent).await;
        assert_eq!(
            independent_snapshot["createSurface"]["dataModel"],
            json!({"draft": "", "summary": {"remainingText": "0 tasks remaining"}}),
            "an independent session starts with no tasks"
        );

        server.abort();
    }

    #[test]
    fn session_ids_are_required_and_validated() {
        assert_eq!(
            parse_session_id(&"/ws?session=browser-example".parse::<Uri>().unwrap()).as_deref(),
            Some("browser-example")
        );
        for uri in [
            "/ws",
            "/other?session=browser-example",
            "/ws?session=",
            "/ws?session=one&session=two",
        ] {
            assert_eq!(parse_session_id(&uri.parse::<Uri>().unwrap()), None);
        }
    }

    type TestSocket = WebSocketStream<tokio_tungstenite::MaybeTlsStream<TcpStream>>;

    async fn connect(address: SocketAddr, session: &str) -> TestSocket {
        let (socket, _) =
            tokio_tungstenite::connect_async(format!("ws://{address}/ws?session={session}"))
                .await
                .expect("connect WebSocket");
        socket
    }

    async fn send(socket: &mut TestSocket, message: &Value) {
        socket
            .send(Message::Text(
                serde_json::to_string(message).expect("message JSON").into(),
            ))
            .await
            .expect("send WebSocket message");
    }

    async fn receive(socket: &mut TestSocket) -> Value {
        let message = timeout(Duration::from_secs(2), socket.next())
            .await
            .expect("receive timed out")
            .expect("WebSocket closed")
            .expect("WebSocket error");
        let Message::Text(text) = message else {
            panic!("expected a standard A2UI text message");
        };
        serde_json::from_str(text.as_str()).expect("standard A2UI JSON")
    }

    async fn receive_response(socket: &mut TestSocket, id: &str) -> Vec<Value> {
        receive_until(socket, |message| {
            message
                .pointer("/agentFunctionResponse/functionCallId")
                .and_then(Value::as_str)
                == Some(id)
        })
        .await
    }

    async fn receive_until(socket: &mut TestSocket, done: impl Fn(&Value) -> bool) -> Vec<Value> {
        let mut messages = Vec::new();
        for _ in 0..32 {
            let message = receive(socket).await;
            let complete = done(&message);
            messages.push(message);
            if complete {
                return messages;
            }
        }
        panic!("expected response was not received: {messages:?}");
    }

    fn add_todo(id: &str, title: &str, surface_id: &str) -> Value {
        todo_command(id, "addTodo", &json!({"title": title}), surface_id)
    }

    fn todo_command(id: &str, name: &str, args: &Value, surface_id: &str) -> Value {
        json!({
            "version": "1.0",
            "callAgentFunction": {
                "surfaceId": surface_id,
                "functionCallId": id,
                "callFunction": {
                    "@call": name,
                    "catalogId": "todo:commands",
                    "args": args
                }
            }
        })
    }

    fn assert_success(messages: &[Value], id: &str) {
        assert!(messages.len() > 1);
        let (response, updates) = messages.split_last().expect("response is last");
        // A reactive command emits data updates and component updates, but no
        // other message kind.
        assert!(updates.iter().all(|message| {
            message.get("updateDataModel").is_some() || message.get("updateComponents").is_some()
        }));
        assert_eq!(
            response.pointer("/agentFunctionResponse/functionCallId"),
            Some(&json!(id))
        );
        assert_eq!(
            response.pointer("/agentFunctionResponse/value"),
            Some(&Value::Null)
        );
    }

    fn assert_error(messages: &[Value], id: &str, code: &str) {
        assert_eq!(messages.len(), 1);
        assert_eq!(
            messages[0].pointer("/agentFunctionResponse/functionCallId"),
            Some(&json!(id))
        );
        assert_eq!(
            messages[0].pointer("/agentFunctionResponse/error/code"),
            Some(&json!(code))
        );
        assert!(
            messages[0]
                .pointer("/agentFunctionResponse/value")
                .is_none()
        );
    }
}
