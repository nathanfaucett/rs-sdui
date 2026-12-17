use std::{
    collections::{HashMap, VecDeque},
    fmt,
    pin::Pin,
    sync::Arc,
};

use a2a::A2AError;
use a2ui::{AgentToRendererMessage, DeleteSurface, RendererToAgentMessage};
use chrono::{DateTime, Utc};
use reactive_ui::{ComponentBuilder, NoopTransport, ReactiveInstance, Signal};
use reactive_ui_a2ui::{A2uiMessage, A2uiRenderer};
use sdui::function::RendererMessageProcessor;
use serde::Serialize;
use tokio::sync::Mutex;

/// The mounted reactive application a session drives.
#[async_trait::async_trait]
pub trait ReactiveApplication<S>: Send + Sync + 'static {
    /// Fresh mount output for the current tree and signal values.
    ///
    /// # Errors
    /// Returns an error when the current tree cannot be rendered.
    fn snapshot(&self) -> Result<Vec<AgentToRendererMessage>, A2AError>;

    /// Handle one renderer-to-agent message and return its updates.
    async fn handle_message(
        &mut self,
        message: RendererToAgentMessage,
    ) -> Result<Vec<AgentToRendererMessage>, A2AError>;

    /// Surface-deletion messages for session teardown.
    fn close(&self) -> Vec<AgentToRendererMessage>;

    /// Current application state for persistence.
    fn state(&self) -> S;

    /// Replace the application state, for example from a persisted snapshot.
    fn restore_state(&mut self, state: S);
}

/// A mounted reactive instance and its application state signal.
pub struct InstanceApplication<B, S>
where
    B: ComponentBuilder,
{
    instance: ReactiveInstance<B, A2uiRenderer, NoopTransport>,
    state: Signal<S>,
}

impl<B, S> InstanceApplication<B, S>
where
    B: ComponentBuilder,
{
    /// Wrap a mounted instance and its state signal.
    pub const fn new(
        instance: ReactiveInstance<B, A2uiRenderer, NoopTransport>,
        state: Signal<S>,
    ) -> Self {
        Self { instance, state }
    }

    /// The mounted instance.
    pub const fn instance(&self) -> &ReactiveInstance<B, A2uiRenderer, NoopTransport> {
        &self.instance
    }

    /// The shared application state signal.
    pub const fn state_signal(&self) -> &Signal<S> {
        &self.state
    }
}

impl<B, S> fmt::Debug for InstanceApplication<B, S>
where
    B: ComponentBuilder,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InstanceApplication")
            .finish_non_exhaustive()
    }
}

#[async_trait::async_trait]
impl<B, S> ReactiveApplication<S> for InstanceApplication<B, S>
where
    B: ComponentBuilder + 'static,
    B::State: Clone,
    S: Clone + PartialEq + Send + Sync + 'static,
{
    fn snapshot(&self) -> Result<Vec<AgentToRendererMessage>, A2AError> {
        let output = self
            .instance
            .snapshot()
            .map_err(|error| A2AError::internal(error.to_string()))?;
        Ok(agent_messages(&output.messages))
    }

    async fn handle_message(
        &mut self,
        message: RendererToAgentMessage,
    ) -> Result<Vec<AgentToRendererMessage>, A2AError> {
        let messages = self
            .instance
            .handle_message(&message)
            .await
            .map_err(|error| A2AError::internal(error.to_string()))?;
        Ok(agent_messages(&messages))
    }

    fn close(&self) -> Vec<AgentToRendererMessage> {
        vec![DeleteSurface::new(self.instance.renderer().surface_id()).into_message()]
    }

    fn state(&self) -> S {
        self.state.get()
    }

    fn restore_state(&mut self, state: S) {
        self.state.set(state);
    }
}

/// Keep only agent-to-renderer messages: the A2A boundary never forwards
/// renderer-initiated calls back to the renderer.
fn agent_messages(messages: &[A2uiMessage]) -> Vec<AgentToRendererMessage> {
    messages
        .iter()
        .filter_map(|message| match message {
            A2uiMessage::Agent(message) => Some(message.clone()),
            A2uiMessage::Renderer(_) => None,
        })
        .collect()
}

/// Future that mounts one session application.
pub type SessionFactoryFuture<S> = Pin<
    Box<
        dyn Future<
                Output = Result<
                    (Box<dyn ReactiveApplication<S>>, RendererMessageProcessor),
                    A2AError,
                >,
            > + Send,
    >,
>;

/// Mounts one reactive application per session.
pub type SessionFactory<S> = Arc<dyn Fn(&str) -> SessionFactoryFuture<S> + Send + Sync + 'static>;
pub type SessionHandle<S> = Arc<Mutex<Session<S>>>;

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub struct SessionIdentity {
    pub principal: String,
    pub tenant: Option<String>,
}

impl SessionIdentity {
    #[must_use]
    pub fn new(principal: &str, tenant: Option<&str>) -> Self {
        Self {
            principal: principal.to_owned(),
            tenant: tenant.map(str::to_owned),
        }
    }
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub struct SessionKey {
    pub principal: String,
    pub tenant: Option<String>,
    pub context_id: String,
}

impl SessionKey {
    pub fn new(principal: Option<&str>, tenant: Option<&str>, context_id: &str) -> Self {
        Self {
            principal: principal.unwrap_or("anonymous").to_owned(),
            tenant: tenant.map(str::to_owned),
            context_id: context_id.to_owned(),
        }
    }
}

pub struct Session<S: 'static> {
    pub application: Box<dyn ReactiveApplication<S>>,
    pub processor: RendererMessageProcessor,
    pub initial_messages: Option<Vec<AgentToRendererMessage>>,
    pub outbox: VecDeque<AgentToRendererMessage>,
    pub last_timestamp: Option<DateTime<Utc>>,
}

impl<S: 'static> Session<S> {
    /// Creates and mounts a new session from the application factory.
    ///
    /// # Errors
    /// Returns an error if the application cannot mount or snapshot.
    pub async fn from_factory(
        factory: &SessionFactory<S>,
        surface_id: impl Into<String>,
    ) -> Result<Self, A2AError> {
        let surface_id = surface_id.into();
        let (application, processor) = factory(&surface_id).await?;
        Self::restore(application, processor, None)
    }

    /// Builds a session from a mounted application and its current snapshot.
    ///
    /// The snapshot is authoritative, the RPC outbox is empty, and pending
    /// function calls are never restored.
    ///
    /// # Errors
    /// Returns an error if the current snapshot cannot be rendered.
    pub fn restore(
        application: Box<dyn ReactiveApplication<S>>,
        processor: RendererMessageProcessor,
        last_timestamp: Option<DateTime<Utc>>,
    ) -> Result<Self, A2AError> {
        let initial_messages = application.snapshot()?;
        Ok(Self {
            application,
            processor,
            initial_messages: Some(initial_messages),
            outbox: VecDeque::new(),
            last_timestamp,
        })
    }

    #[must_use]
    pub fn state(&self) -> S {
        self.application.state()
    }

    #[must_use]
    pub const fn last_timestamp(&self) -> Option<DateTime<Utc>> {
        self.last_timestamp
    }
}

#[async_trait::async_trait]
pub trait SessionStore<S: 'static>: Send + Sync + 'static {
    /// Returns a live session or restores one with `Session::restore`.
    async fn get_or_create(
        &self,
        key: &SessionKey,
        surface_id: &str,
        factory: &SessionFactory<S>,
    ) -> Result<SessionHandle<S>, A2AError>;

    /// Atomically saves application state and its last timestamp.
    ///
    /// Do not persist the initial messages, RPC outbox, or pending function calls.
    async fn save(&self, key: &SessionKey, session: &Session<S>) -> Result<(), A2AError>;
}

impl<S> fmt::Debug for Session<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session").finish_non_exhaustive()
    }
}

#[derive(Clone)]
pub struct InMemorySessionStore<S: 'static> {
    sessions: Arc<Mutex<HashMap<SessionKey, SessionHandle<S>>>>,
}

impl<S: 'static> Default for InMemorySessionStore<S> {
    fn default() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl<S: 'static> fmt::Debug for InMemorySessionStore<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InMemorySessionStore")
            .finish_non_exhaustive()
    }
}

#[async_trait::async_trait]
impl<S: Serialize + Send + Sync + 'static> SessionStore<S> for InMemorySessionStore<S> {
    async fn get_or_create(
        &self,
        key: &SessionKey,
        surface_id: &str,
        factory: &SessionFactory<S>,
    ) -> Result<SessionHandle<S>, A2AError> {
        let mut sessions = self.sessions.lock().await;
        if let Some(session) = sessions.get(key) {
            return Ok(Arc::clone(session));
        }
        let session = Arc::new(Mutex::new(
            Session::from_factory(factory, surface_id).await?,
        ));
        sessions.insert(key.clone(), Arc::clone(&session));
        drop(sessions);
        Ok(session)
    }

    async fn save(&self, _key: &SessionKey, _session: &Session<S>) -> Result<(), A2AError> {
        Ok(())
    }
}
