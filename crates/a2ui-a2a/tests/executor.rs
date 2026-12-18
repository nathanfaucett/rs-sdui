#![cfg(feature = "server")]

use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};

use a2a::{Message, Part, Role, StreamResponse, Task, TaskState, TaskStatus};
use a2a_server::{AgentExecutor, ExecutorContext, User};
use a2ui::{
    AgentToRendererMessage, CallAgentFunction, FunctionCall, ProtocolVersion, RendererCapabilities,
    RendererCapability, RendererToAgentMessage,
};
use a2ui_a2a::{
    InMemorySessionStore, InstanceApplication, ReactiveApplication, SduiExecutor, SessionFactory,
    SessionFactoryFuture, SessionHandle, SessionKey, SessionStore, decode_task, renderer_data_part,
    renderer_metadata,
};
use futures::{StreamExt, executor::block_on};
use sdui::function::{Catalog, CatalogSet, RendererMessageProcessor};
use sdui_todo::{COMMAND_CATALOG_ID, TodoApp};
use tokio::{
    spawn,
    sync::{Mutex, Notify},
    task::yield_now,
    time::timeout,
};

const CONTEXT_ID: &str = "context-1";
const SURFACE_ID: &str = "a2a.mount";
const BASIC_CATALOG_ID: &str = "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json";
const FUNCTION_CATALOG_ID: &str = "test:functions";

fn capabilities() -> RendererCapabilities {
    RendererCapabilities {
        v1_0: RendererCapability {
            supported_catalog_ids: vec![BASIC_CATALOG_ID.into(), FUNCTION_CATALOG_ID.into()],
            inline_catalogs: None,
        },
    }
}

fn metadata() -> HashMap<String, serde_json::Value> {
    renderer_metadata(&capabilities(), None).unwrap()
}

/// A session factory that mounts the todo application per session.
fn factory() -> impl Fn(&str) -> SessionFactoryFuture<TodoApp> + Send + Sync + 'static {
    |surface_id| {
        let surface_id = surface_id.to_owned();
        Box::pin(async move {
            let (instance, app) = sdui_todo::mount(&surface_id)
                .await
                .map_err(|error| a2a::A2AError::internal(error.to_string()))?;
            Ok((
                Box::new(InstanceApplication::new(instance, app))
                    as Box<dyn ReactiveApplication<TodoApp>>,
                processor(),
            ))
        })
    }
}

/// Counts session mounts, not view evaluations: reactive views build once.
fn counted_factory(
    evaluations: Arc<AtomicUsize>,
) -> impl Fn(&str) -> SessionFactoryFuture<TodoApp> + Send + Sync + 'static {
    move |surface_id| {
        evaluations.fetch_add(1, Ordering::SeqCst);
        factory()(surface_id)
    }
}

fn processor() -> RendererMessageProcessor {
    let catalogs = CatalogSet::new([
        Catalog::from_json(include_str!(
            "../../../packages/a2ui-svelte-basic/catalog.json"
        ))
        .unwrap(),
        Catalog::from_json(include_str!("../../sdui/tests/function/test_catalog.json")).unwrap(),
    ])
    .unwrap();
    let mut processor = RendererMessageProcessor::new(catalogs);
    processor
        .agent_functions_mut()
        .register(
            FUNCTION_CATALOG_ID,
            "shared",
            |args: serde_json::Value, _context| async move {
                let value = args
                    .get("value")
                    .and_then(serde_json::Value::as_str)
                    .unwrap()
                    .replace("${name}", "A2A");
                Ok::<_, a2ui::FunctionError>(value)
            },
        )
        .unwrap();
    processor
}

fn add_todo_message(surface_id: &str) -> RendererToAgentMessage {
    RendererToAgentMessage::CallAgentFunction(a2ui::CallAgentFunctionMessage {
        version: ProtocolVersion::V1_0,
        call_agent_function: CallAgentFunction::new(
            surface_id,
            "add-a2a-task",
            FunctionCall::new("addTodo")
                .catalog_id(COMMAND_CATALOG_ID)
                .arg("title", "A2A task"),
        )
        .unwrap(),
    })
}

fn text_message() -> Message {
    let mut message = Message::new(
        Role::User,
        vec![Part::text("Show the current A2UI surface")],
    );
    message.context_id = Some(CONTEXT_ID.into());
    message.metadata = Some(metadata());
    message
}

fn renderer_message(message: RendererToAgentMessage) -> Message {
    let mut message = Message::new(Role::User, vec![renderer_data_part(&[message]).unwrap()]);
    message.context_id = Some(CONTEXT_ID.into());
    message.metadata = Some(metadata());
    message
}

/// Asserts that a task added a todo with the expected ID and title.
fn assert_task_title(task: &Task, id: u64, title: &str) {
    let path = TodoApp::paths().todos(id).title();
    assert!(
        decode_task(task).messages.iter().any(|message| {
            matches!(
                message,
                AgentToRendererMessage::UpdateDataModel(update)
                    if update.update_data_model.surface_id == SURFACE_ID
                        && update.update_data_model.path.as_deref() == Some(path.as_str())
                        && update.update_data_model.value.as_str() == Some(title)
            )
        }),
        "expected a data update for {path}"
    );
}

/// The title of one task in the first snapshot's data model.
fn surface_task_title(messages: &[AgentToRendererMessage], id: u64) -> Option<String> {
    let AgentToRendererMessage::CreateSurface(surface) = &messages[0] else {
        panic!("expected createSurface")
    };
    serde_json::Value::Object(
        surface
            .create_surface
            .data_model
            .as_ref()
            .unwrap()
            .0
            .clone(),
    )
    .pointer(TodoApp::paths().todos(id).title().as_str())
    .and_then(|value| value.as_str().map(str::to_owned))
}

async fn execute(executor: &SduiExecutor<TodoApp>, task_id: &str, message: Message) -> Task {
    execute_identity(
        executor,
        task_id,
        message,
        CONTEXT_ID,
        Some(User::authenticated("test")),
        None,
    )
    .await
}

fn execution_context(
    task_id: &str,
    mut message: Message,
    context_id: &str,
    user: Option<User>,
    tenant: Option<String>,
) -> (ExecutorContext, Task) {
    message.context_id = Some(context_id.into());
    let task = Task {
        id: task_id.into(),
        context_id: context_id.into(),
        status: TaskStatus {
            state: TaskState::Working,
            message: None,
            timestamp: None,
        },
        artifacts: None,
        history: Some(vec![message.clone()]),
        metadata: None,
    };
    let context = ExecutorContext {
        message: Some(message.clone()),
        task_id: task_id.into(),
        stored_task: Some(task.clone()),
        context_id: context_id.into(),
        metadata: message.metadata,
        user,
        service_params: HashMap::new(),
        tenant,
    };
    (context, task)
}

async fn execute_identity(
    executor: &SduiExecutor<TodoApp>,
    task_id: &str,
    message: Message,
    context_id: &str,
    user: Option<User>,
    tenant: Option<String>,
) -> Task {
    try_execute_identity(executor, task_id, message, context_id, user, tenant)
        .await
        .unwrap()
}

async fn try_execute_identity(
    executor: &SduiExecutor<TodoApp>,
    task_id: &str,
    message: Message,
    context_id: &str,
    user: Option<User>,
    tenant: Option<String>,
) -> Result<Task, a2a::A2AError> {
    let (context, task) = execution_context(task_id, message, context_id, user, tenant);
    let mut task_snapshot = task;
    let mut events = executor.execute(context);
    while let Some(event) = events.next().await {
        match event? {
            StreamResponse::Task(task) => task_snapshot = task,
            StreamResponse::ArtifactUpdate(update) => {
                task_snapshot
                    .artifacts
                    .get_or_insert_with(Vec::new)
                    .push(update.artifact);
            }
            StreamResponse::StatusUpdate(update) => task_snapshot.status = update.status,
            StreamResponse::Message(_) => {}
        }
    }
    Ok(task_snapshot)
}

#[tokio::test]
async fn executor_rejects_missing_authenticated_principal() {
    let executor = SduiExecutor::new(BASIC_CATALOG_ID, SURFACE_ID, factory());
    let failed = try_execute_identity(
        &executor,
        "task-unauthenticated",
        text_message(),
        CONTEXT_ID,
        None,
        None,
    )
    .await
    .unwrap();
    assert_eq!(failed.status.state, TaskState::Failed);
}

#[tokio::test]
async fn executor_supports_start_action_and_agent_function() {
    let evaluations = Arc::new(AtomicUsize::new(0));
    let executor = SduiExecutor::new(
        BASIC_CATALOG_ID,
        SURFACE_ID,
        counted_factory(Arc::clone(&evaluations)),
    );
    let initial = execute(&executor, "task-1", text_message()).await;
    let initial_messages = decode_task(&initial).messages;
    assert_eq!(initial_messages.len(), 1);
    let AgentToRendererMessage::CreateSurface(surface) = &initial_messages[0] else {
        panic!("expected initial createSurface")
    };
    assert_eq!(surface.create_surface.surface_id, SURFACE_ID);
    let wrong_surface = add_todo_message("other.surface");
    let rejected = execute(&executor, "task-2", renderer_message(wrong_surface)).await;
    let messages = decode_task(&rejected).messages;
    assert_eq!(messages.len(), 1);
    assert!(matches!(
        &messages[0],
        AgentToRendererMessage::AgentFunctionResponse(response)
            if response.agent_function_response.function_call_id() == "add-a2a-task"
                && matches!(
                    response.agent_function_response.result(),
                    a2ui::FunctionResult::Error(error) if error.code == "INVALID_FUNCTION_CALL"
                )
    ));

    let after_action = execute(
        &executor,
        "task-3",
        renderer_message(add_todo_message(SURFACE_ID)),
    )
    .await;
    assert_task_title(&after_action, 1, "A2A task");
    // The keyed list mounts the new row instead of re-emitting the surface.
    assert!(
        decode_task(&after_action)
            .messages
            .iter()
            .any(|message| matches!(message, AgentToRendererMessage::UpdateComponents(_)))
    );

    let call = CallAgentFunction::new(
        SURFACE_ID,
        "call-1",
        FunctionCall::new("shared")
            .catalog_id(FUNCTION_CATALOG_ID)
            .arg("value", "Hello ${name}"),
    )
    .unwrap();
    let after_call = execute(
        &executor,
        "task-4",
        renderer_message(RendererToAgentMessage::CallAgentFunction(
            a2ui::CallAgentFunctionMessage {
                version: ProtocolVersion::V1_0,
                call_agent_function: call,
            },
        )),
    )
    .await;
    let call_messages = decode_task(&after_call).messages;
    assert_eq!(call_messages.len(), 1);
    assert!(matches!(
        &call_messages[0],
        AgentToRendererMessage::AgentFunctionResponse(response)
            if response.agent_function_response.function_call_id() == "call-1"
    ));
    assert_eq!(evaluations.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn registered_function_error_does_not_fall_back_to_an_application_command() {
    let handler_calls = Arc::new(AtomicUsize::new(0));
    let executor = SduiExecutor::new(BASIC_CATALOG_ID, SURFACE_ID, {
        let handler_calls = Arc::clone(&handler_calls);
        move |surface_id| {
            let handler_calls = Arc::clone(&handler_calls);
            let surface_id = surface_id.to_owned();
            Box::pin(async move {
                let mut inputs = vec![
                    Catalog::from_json(include_str!("../../sdui/tests/function/test_catalog.json"))
                        .unwrap(),
                ];
                inputs.extend(
                    sdui_todo::catalog_documents()
                        .into_iter()
                        .map(|document| Catalog::from_value(document).unwrap()),
                );
                let catalogs = CatalogSet::new(inputs).unwrap();
                let mut processor = RendererMessageProcessor::new(catalogs);
                processor
                    .agent_functions_mut()
                    .register(COMMAND_CATALOG_ID, "addTodo", {
                        let handler_calls = Arc::clone(&handler_calls);
                        move |_args: serde_json::Value, _context| {
                            handler_calls.fetch_add(1, Ordering::SeqCst);
                            async {
                                Err::<serde_json::Value, _>(a2ui::FunctionError {
                                    code: "UNKNOWN_FUNCTION".into(),
                                    message: "registered handler rejected the call".into(),
                                })
                            }
                        }
                    })
                    .unwrap();
                let (instance, app) = sdui_todo::mount(&surface_id)
                    .await
                    .map_err(|error| a2a::A2AError::internal(error.to_string()))?;
                Ok((
                    Box::new(InstanceApplication::new(instance, app))
                        as Box<dyn ReactiveApplication<TodoApp>>,
                    processor,
                ))
            })
        }
    });
    execute(&executor, "task-register-initial", text_message()).await;

    let task = execute(
        &executor,
        "task-register-error",
        renderer_message(add_todo_message(SURFACE_ID)),
    )
    .await;
    let messages = decode_task(&task).messages;
    assert_eq!(messages.len(), 1);
    assert!(matches!(
        &messages[0],
        AgentToRendererMessage::AgentFunctionResponse(response)
            if response.agent_function_response.function_call_id() == "add-a2a-task"
                && matches!(
                    response.agent_function_response.result(),
                    a2ui::FunctionResult::Error(error)
                        if error.code == "UNKNOWN_FUNCTION"
                            && error.message == "registered handler rejected the call"
                )
    ));
    assert_eq!(handler_calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn session_close_uses_mount_identity_without_reevaluating_the_template() {
    let evaluations = Arc::new(AtomicUsize::new(0));
    let factory: SessionFactory<TodoApp> = Arc::new(counted_factory(Arc::clone(&evaluations)));
    let session = a2ui_a2a::Session::from_factory(&factory, SURFACE_ID)
        .await
        .unwrap();
    let messages = session.application.close();
    assert!(matches!(
        messages.as_slice(),
        [AgentToRendererMessage::DeleteSurface(delete)]
            if delete.delete_surface.surface_id == SURFACE_ID
    ));
    assert_eq!(evaluations.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn failed_session_mount_publishes_nothing_and_is_not_cached() {
    let attempts = Arc::new(AtomicUsize::new(0));
    let executor = SduiExecutor::new(BASIC_CATALOG_ID, SURFACE_ID, {
        let attempts = Arc::clone(&attempts);
        move |surface_id| {
            let attempts = Arc::clone(&attempts);
            let surface_id = surface_id.to_owned();
            Box::pin(async move {
                if attempts.fetch_add(1, Ordering::SeqCst) == 0 {
                    Err(a2a::A2AError::internal("invalid application"))
                } else {
                    factory()(&surface_id).await
                }
            })
        }
    });

    let failed = execute(&executor, "task-invalid", text_message()).await;
    assert_eq!(failed.status.state, TaskState::Failed);
    assert_eq!(decode_task(&failed).messages, Vec::new());

    let mounted = execute(&executor, "task-valid", text_message()).await;
    assert_eq!(mounted.status.state, TaskState::Completed);
    assert_eq!(decode_task(&mounted).messages.len(), 1);
    let cached = execute(&executor, "task-cached", text_message()).await;
    assert_eq!(decode_task(&cached).messages, Vec::new());
    assert_eq!(attempts.load(Ordering::SeqCst), 2);
}

#[derive(Clone, Default)]
struct RecordingStore {
    inner: InMemorySessionStore<TodoApp>,
    saves: Arc<AtomicUsize>,
}

#[async_trait::async_trait]
impl SessionStore<TodoApp> for RecordingStore {
    async fn get_or_create(
        &self,
        key: &SessionKey,
        surface_id: &str,
        factory: &SessionFactory<TodoApp>,
    ) -> Result<SessionHandle<TodoApp>, a2a::A2AError> {
        self.inner.get_or_create(key, surface_id, factory).await
    }

    async fn save(
        &self,
        _key: &SessionKey,
        session: &a2ui_a2a::Session<TodoApp>,
    ) -> Result<(), a2a::A2AError> {
        assert_eq!(session.state().next_id, 1);
        self.saves.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

#[tokio::test]
async fn custom_session_store_receives_saved_state() {
    let store = RecordingStore::default();
    let saves = Arc::clone(&store.saves);
    let executor = SduiExecutor::with_store(BASIC_CATALOG_ID, SURFACE_ID, factory(), store);
    execute(&executor, "task-1", text_message()).await;
    assert_eq!(saves.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn sessions_are_independent_by_context_and_principal() {
    let executor = SduiExecutor::new(BASIC_CATALOG_ID, SURFACE_ID, factory());
    execute(&executor, "task-1", text_message()).await;

    let other_initial = execute_identity(
        &executor,
        "task-2",
        text_message(),
        "other-context",
        Some(User::authenticated("test")),
        None,
    )
    .await;
    let other_initial_messages = decode_task(&other_initial).messages;
    let AgentToRendererMessage::CreateSurface(other_surface) = &other_initial_messages[0] else {
        panic!("expected independent createSurface")
    };
    assert_eq!(
        other_surface
            .create_surface
            .data_model
            .as_ref()
            .unwrap()
            .0
            .get("draft")
            .and_then(serde_json::Value::as_str),
        Some("")
    );

    let first_add = execute(
        &executor,
        "task-3",
        renderer_message(add_todo_message(SURFACE_ID)),
    )
    .await;
    assert_task_title(&first_add, 1, "A2A task");

    let other_add = execute_identity(
        &executor,
        "task-4",
        renderer_message(add_todo_message(SURFACE_ID)),
        "other-context",
        Some(User::authenticated("test")),
        None,
    )
    .await;
    assert_task_title(&other_add, 1, "A2A task");

    let alice_initial = execute_identity(
        &executor,
        "task-5",
        text_message(),
        CONTEXT_ID,
        Some(User::authenticated("alice")),
        None,
    )
    .await;
    let bob_initial = execute_identity(
        &executor,
        "task-6",
        text_message(),
        CONTEXT_ID,
        Some(User::authenticated("bob")),
        None,
    )
    .await;
    assert!(matches!(
        decode_task(&alice_initial).messages[0],
        AgentToRendererMessage::CreateSurface(_)
    ));
    assert!(matches!(
        decode_task(&bob_initial).messages[0],
        AgentToRendererMessage::CreateSurface(_)
    ));

    let alice_add = execute_identity(
        &executor,
        "task-7",
        renderer_message(add_todo_message(SURFACE_ID)),
        CONTEXT_ID,
        Some(User::authenticated("alice")),
        None,
    )
    .await;
    let bob_add = execute_identity(
        &executor,
        "task-8",
        renderer_message(add_todo_message(SURFACE_ID)),
        CONTEXT_ID,
        Some(User::authenticated("bob")),
        None,
    )
    .await;
    for task in [alice_add, bob_add] {
        assert_task_title(&task, 1, "A2A task");
    }
}

struct RestoringStore {
    timestamp: chrono::DateTime<chrono::Utc>,
    evaluations: Arc<AtomicUsize>,
}

#[async_trait::async_trait]
impl SessionStore<TodoApp> for RestoringStore {
    async fn get_or_create(
        &self,
        _key: &SessionKey,
        surface_id: &str,
        _factory: &SessionFactory<TodoApp>,
    ) -> Result<SessionHandle<TodoApp>, a2a::A2AError> {
        let (instance, app) = block_on(sdui_todo::mount(surface_id)).expect("mount todo");
        app.set(TodoApp {
            next_id: 7,
            ..TodoApp::default()
        });
        self.evaluations.fetch_add(1, Ordering::SeqCst);
        let session = a2ui_a2a::Session::restore(
            Box::new(InstanceApplication::new(instance, app)),
            processor(),
            Some(self.timestamp),
        )?;
        Ok(Arc::new(Mutex::new(session)))
    }

    async fn save(
        &self,
        _key: &SessionKey,
        _session: &a2ui_a2a::Session<TodoApp>,
    ) -> Result<(), a2a::A2AError> {
        Ok(())
    }
}

#[tokio::test]
async fn restored_sessions_start_from_state_without_replaying_rpc() {
    let evaluations = Arc::new(AtomicUsize::new(0));
    let timestamp = chrono::DateTime::parse_from_rfc3339("2026-01-01T00:00:00Z")
        .unwrap()
        .with_timezone(&chrono::Utc);
    let executor = SduiExecutor::with_store(
        BASIC_CATALOG_ID,
        SURFACE_ID,
        factory(),
        RestoringStore {
            timestamp,
            evaluations: Arc::clone(&evaluations),
        },
    );
    let restored = execute(&executor, "task-restored", text_message()).await;
    let messages = decode_task(&restored).messages;
    assert_eq!(messages.len(), 1);
    let AgentToRendererMessage::CreateSurface(surface) = &messages[0] else {
        panic!("expected one authoritative restored surface")
    };
    assert_eq!(surface.create_surface.surface_id, SURFACE_ID);
    assert_eq!(
        surface
            .create_surface
            .data_model
            .as_ref()
            .unwrap()
            .0
            .get("summary")
            .and_then(|summary| summary.get("remainingText"))
            .and_then(serde_json::Value::as_str),
        Some("0 tasks remaining")
    );
    assert!(restored.status.timestamp.unwrap() > timestamp);
    assert_eq!(evaluations.load(Ordering::SeqCst), 1);

    let after_action = execute(
        &executor,
        "task-restored-action",
        renderer_message(add_todo_message(SURFACE_ID)),
    )
    .await;
    let action_messages = decode_task(&after_action).messages;
    // The restoring store mounts a fresh session per execute, so the answer
    // starts with one authoritative surface that carries the new row.
    let AgentToRendererMessage::CreateSurface(after_surface) = &action_messages[0] else {
        panic!("expected the restored surface after the command")
    };
    assert_eq!(after_surface.create_surface.surface_id, SURFACE_ID);
    // The new row mounts through an incremental update, not the snapshot.
    assert!(
        action_messages
            .iter()
            .any(|message| matches!(message, AgentToRendererMessage::UpdateComponents(_)))
    );
    // The restored next ID is 7, so the first new task gets ID 7.
    assert_task_title(&after_action, 7, "A2A task");
    assert_eq!(evaluations.load(Ordering::SeqCst), 2);
}

#[derive(Clone, Default)]
struct FailingStore {
    inner: InMemorySessionStore<TodoApp>,
    fail_next: Arc<AtomicBool>,
}

#[async_trait::async_trait]
impl SessionStore<TodoApp> for FailingStore {
    async fn get_or_create(
        &self,
        key: &SessionKey,
        surface_id: &str,
        factory: &SessionFactory<TodoApp>,
    ) -> Result<SessionHandle<TodoApp>, a2a::A2AError> {
        self.inner.get_or_create(key, surface_id, factory).await
    }

    async fn save(
        &self,
        key: &SessionKey,
        session: &a2ui_a2a::Session<TodoApp>,
    ) -> Result<(), a2a::A2AError> {
        if self.fail_next.swap(false, Ordering::SeqCst) {
            return Err(a2a::A2AError::internal("injected session save failure"));
        }
        self.inner.save(key, session).await
    }
}

#[tokio::test]
async fn failed_saves_restore_renderer_calls_and_authoritative_surface() {
    let store = FailingStore::default();
    let fail_next = Arc::clone(&store.fail_next);
    let evaluations = Arc::new(AtomicUsize::new(0));
    let executor = SduiExecutor::with_store(
        BASIC_CATALOG_ID,
        SURFACE_ID,
        counted_factory(Arc::clone(&evaluations)),
        store,
    );
    let call = || {
        FunctionCall::new("shared")
            .catalog_id(FUNCTION_CATALOG_ID)
            .arg("value", "persist")
    };

    fail_next.store(true, Ordering::SeqCst);
    let _error = executor
        .queue_renderer_function(
            &SessionKey::new(Some("test"), None, CONTEXT_ID),
            "renderer-call-save",
            call(),
            None,
        )
        .await
        .unwrap_err();
    let pending = executor
        .queue_renderer_function(
            &SessionKey::new(Some("test"), None, CONTEXT_ID),
            "renderer-call-save",
            call(),
            None,
        )
        .await
        .unwrap();
    fail_next.store(true, Ordering::SeqCst);
    let failed = try_execute_identity(
        &executor,
        "task-1",
        text_message(),
        CONTEXT_ID,
        Some(User::authenticated("test")),
        None,
    )
    .await
    .unwrap();
    assert_eq!(failed.status.state, TaskState::Failed);
    let initial = execute(&executor, "task-2", text_message()).await;
    let initial_messages = decode_task(&initial).messages;
    assert_eq!(
        initial_messages
            .iter()
            .filter(|message| matches!(message, AgentToRendererMessage::CreateSurface(_)))
            .count(),
        1
    );
    assert_eq!(
        initial_messages
            .iter()
            .filter(|message| {
                matches!(
                    message,
                    AgentToRendererMessage::CallRendererFunction(call)
                        if call.call_renderer_function.function_call_id() == "renderer-call-save"
                )
            })
            .count(),
        1
    );
    execute(
        &executor,
        "task-3",
        renderer_message(
            a2ui::FunctionResponse::success("renderer-call-save", "saved").into_renderer_message(),
        ),
    )
    .await;
    assert_eq!(pending.await.unwrap(), serde_json::json!("saved"));
    let action = add_todo_message(SURFACE_ID);
    fail_next.store(true, Ordering::SeqCst);
    let failed = try_execute_identity(
        &executor,
        "task-4",
        renderer_message(action),
        CONTEXT_ID,
        Some(User::authenticated("test")),
        None,
    )
    .await
    .unwrap();
    assert_eq!(failed.status.state, TaskState::Failed);
    let recovered = execute(&executor, "task-5", text_message()).await;
    let recovered_messages = decode_task(&recovered).messages;
    assert_eq!(
        surface_task_title(&recovered_messages, 1).as_deref(),
        Some("A2A task")
    );
    assert_eq!(evaluations.load(Ordering::SeqCst), 1);
}

#[derive(Clone, Default)]
struct BlockingStore {
    inner: InMemorySessionStore<TodoApp>,
    block_next: Arc<AtomicBool>,
    entered: Arc<Notify>,
    resume: Arc<Notify>,
}

#[async_trait::async_trait]
impl SessionStore<TodoApp> for BlockingStore {
    async fn get_or_create(
        &self,
        key: &SessionKey,
        surface_id: &str,
        factory: &SessionFactory<TodoApp>,
    ) -> Result<SessionHandle<TodoApp>, a2a::A2AError> {
        if self.block_next.swap(false, Ordering::SeqCst) {
            self.entered.notify_one();
            self.resume.notified().await;
        }
        self.inner.get_or_create(key, surface_id, factory).await
    }

    async fn save(
        &self,
        key: &SessionKey,
        session: &a2ui_a2a::Session<TodoApp>,
    ) -> Result<(), a2a::A2AError> {
        self.inner.save(key, session).await
    }
}

#[tokio::test]
async fn dropping_execution_wakes_later_cancellation() {
    let store = BlockingStore::default();
    let entered = Arc::clone(&store.entered);
    let block_next = Arc::clone(&store.block_next);
    let executor = SduiExecutor::with_store(BASIC_CATALOG_ID, SURFACE_ID, factory(), store);
    execute(&executor, "task-1", text_message()).await;
    block_next.store(true, Ordering::SeqCst);

    let (context, task) = execution_context(
        "task-drop-running",
        text_message(),
        CONTEXT_ID,
        Some(User::authenticated("test")),
        None,
    );
    let (cancel_context, _) = execution_context(
        "task-drop-running",
        text_message(),
        CONTEXT_ID,
        Some(User::authenticated("test")),
        None,
    );
    let cancel_context = ExecutorContext {
        message: None,
        stored_task: Some(task),
        ..cancel_context
    };
    let execution = spawn(executor.execute(context).collect::<Vec<_>>());
    entered.notified().await;
    execution.abort();
    let _join_error = execution.await.unwrap_err();

    let cancellation = timeout(
        Duration::from_secs(2),
        executor.cancel(cancel_context).collect::<Vec<_>>(),
    )
    .await
    .unwrap();
    assert!(matches!(
        cancellation[0],
        Ok(StreamResponse::Task(Task {
            status: TaskStatus {
                state: TaskState::Canceled,
                ..
            },
            ..
        }))
    ));
}

#[tokio::test]
async fn dropping_events_retains_output_for_cancellation() {
    let executor = SduiExecutor::new(BASIC_CATALOG_ID, SURFACE_ID, factory());
    execute(&executor, "task-1", text_message()).await;
    let (context, task) = execution_context(
        "task-drop-events",
        renderer_message(add_todo_message(SURFACE_ID)),
        CONTEXT_ID,
        Some(User::authenticated("test")),
        None,
    );
    let (cancel_context, _) = execution_context(
        "task-drop-events",
        text_message(),
        CONTEXT_ID,
        Some(User::authenticated("test")),
        None,
    );
    let cancel_context = ExecutorContext {
        message: None,
        stored_task: Some(task),
        ..cancel_context
    };

    let mut events = executor.execute(context);
    assert!(matches!(
        events.next().await.unwrap().unwrap(),
        StreamResponse::ArtifactUpdate(_)
    ));
    drop(events);

    let cancellation = timeout(
        Duration::from_secs(2),
        executor.cancel(cancel_context).collect::<Vec<_>>(),
    )
    .await
    .unwrap();
    let Ok(StreamResponse::Task(canceled)) = &cancellation[0] else {
        panic!("expected canceled task")
    };
    assert_task_title(canceled, 1, "A2A task");
}

#[tokio::test]
async fn cancellation_before_session_acquisition_stops_function_work() {
    let store = BlockingStore::default();
    let entered = Arc::clone(&store.entered);
    let resume = Arc::clone(&store.resume);
    let block_next = Arc::clone(&store.block_next);
    let executor = SduiExecutor::with_store(BASIC_CATALOG_ID, SURFACE_ID, factory(), store);
    execute(&executor, "task-1", text_message()).await;
    block_next.store(true, Ordering::SeqCst);

    let call = CallAgentFunction::new(
        SURFACE_ID,
        "call-cancel-before-store",
        FunctionCall::new("shared")
            .catalog_id(FUNCTION_CATALOG_ID)
            .arg("value", "stop"),
    )
    .unwrap();
    let message = renderer_message(RendererToAgentMessage::CallAgentFunction(
        a2ui::CallAgentFunctionMessage {
            version: ProtocolVersion::V1_0,
            call_agent_function: call,
        },
    ));
    let (context, task) = execution_context(
        "task-cancel",
        message,
        CONTEXT_ID,
        Some(User::authenticated("test")),
        None,
    );
    let (cancel_context, _) = execution_context(
        "task-cancel",
        text_message(),
        CONTEXT_ID,
        Some(User::authenticated("test")),
        None,
    );
    let cancel_context = ExecutorContext {
        message: None,
        stored_task: Some(task),
        ..cancel_context
    };

    let events = executor.execute(context);
    let execution = spawn(events.collect::<Vec<_>>());
    entered.notified().await;
    let cancel = spawn(executor.cancel(cancel_context).collect::<Vec<_>>());
    yield_now().await;
    resume.notify_one();

    let cancellation = timeout(Duration::from_secs(2), cancel)
        .await
        .unwrap()
        .unwrap();
    let execution = timeout(Duration::from_secs(2), execution)
        .await
        .unwrap()
        .unwrap();
    for event in cancellation.into_iter().chain(execution) {
        let event = event.unwrap();
        let messages = match event {
            StreamResponse::Task(task) => decode_task(&task).messages,
            StreamResponse::ArtifactUpdate(update) => update
                .artifact
                .parts
                .iter()
                .flat_map(|part| a2ui_a2a::decode_agent_messages(part).unwrap().messages)
                .collect(),
            _ => Vec::new(),
        };
        assert!(!messages.iter().any(|message| {
            matches!(message, AgentToRendererMessage::AgentFunctionResponse(_))
        }));
    }
}
