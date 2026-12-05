#[cfg(feature = "function")]
use std::collections::BTreeMap;
use std::{fmt, pin::Pin};

use a2ui::{AgentToRendererMessage, RendererToAgentMessage};
use serde::Serialize;
#[cfg(feature = "function")]
use serde_json::Value;

use crate::{Application, ApplicationError, MaybeSend, MaybeSync, MountedApplication};

#[cfg(not(target_arch = "wasm32"))]
pub type ApplicationFuture<'a> = Pin<
    Box<dyn Future<Output = Result<Vec<AgentToRendererMessage>, ApplicationError>> + Send + 'a>,
>;
#[cfg(target_arch = "wasm32")]
pub type ApplicationFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Vec<AgentToRendererMessage>, ApplicationError>> + 'a>>;

#[cfg(not(target_arch = "wasm32"))]
pub trait ErasedMountedApplication: Send + Sync {
    fn contains_surface(&self, surface_id: &str) -> bool;
    fn append_surface_ids(&self, output: &mut Vec<String>);
    fn append_snapshots(&self, output: &mut Vec<AgentToRendererMessage>);
    #[cfg(feature = "function")]
    fn catalog_documents(&self) -> &[Value];
    fn handle_message(&mut self, message: RendererToAgentMessage) -> ApplicationFuture<'_>;
    fn close_into(self: Box<Self>, output: &mut Vec<AgentToRendererMessage>);
}

#[cfg(target_arch = "wasm32")]
pub trait ErasedMountedApplication {
    fn contains_surface(&self, surface_id: &str) -> bool;
    fn append_surface_ids(&self, output: &mut Vec<String>);
    fn append_snapshots(&self, output: &mut Vec<AgentToRendererMessage>);
    #[cfg(feature = "function")]
    fn catalog_documents(&self) -> &[Value];
    fn handle_message(&mut self, message: RendererToAgentMessage) -> ApplicationFuture<'_>;
    fn close_into(self: Box<Self>, output: &mut Vec<AgentToRendererMessage>);
}

pub struct EmbeddedApplication {
    pub name: String,
    pub host_component_id: String,
    application: Box<dyn ErasedApplication>,
}

impl fmt::Debug for EmbeddedApplication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EmbeddedApplication")
            .field("name", &self.name)
            .field("host_component_id", &self.host_component_id)
            .finish_non_exhaustive()
    }
}

impl EmbeddedApplication {
    pub fn new<S>(name: String, application: Application<S>) -> Self
    where
        S: Serialize + MaybeSend + MaybeSync + 'static,
    {
        Self {
            name,
            host_component_id: String::new(),
            application: Box::new(ApplicationDefinition(application)),
        }
    }

    #[cfg(feature = "function")]
    pub fn export_catalogs(&self) -> Result<Vec<Value>, ApplicationError> {
        self.application.export_catalogs()
    }
}

pub struct PendingEmbed {
    pub surface_id: String,
    application: EmbeddedApplication,
}

impl PendingEmbed {
    pub const fn new(surface_id: String, application: EmbeddedApplication) -> Self {
        Self {
            surface_id,
            application,
        }
    }

    pub fn mount(
        self,
    ) -> Result<
        (
            Box<dyn ErasedMountedApplication>,
            Vec<AgentToRendererMessage>,
        ),
        ApplicationError,
    > {
        self.application.application.mount(self.surface_id)
    }
}

struct ApplicationDefinition<S>(Application<S>);

#[cfg(not(target_arch = "wasm32"))]
trait ErasedApplication: Send {
    fn mount(
        self: Box<Self>,
        surface_id: String,
    ) -> Result<
        (
            Box<dyn ErasedMountedApplication>,
            Vec<AgentToRendererMessage>,
        ),
        ApplicationError,
    >;

    #[cfg(feature = "function")]
    fn export_catalogs(&self) -> Result<Vec<Value>, ApplicationError>;
}

#[cfg(target_arch = "wasm32")]
trait ErasedApplication {
    fn mount(
        self: Box<Self>,
        surface_id: String,
    ) -> Result<
        (
            Box<dyn ErasedMountedApplication>,
            Vec<AgentToRendererMessage>,
        ),
        ApplicationError,
    >;

    #[cfg(feature = "function")]
    fn export_catalogs(&self) -> Result<Vec<Value>, ApplicationError>;
}

impl<S> ErasedApplication for ApplicationDefinition<S>
where
    S: Serialize + MaybeSend + MaybeSync + 'static,
{
    fn mount(
        self: Box<Self>,
        surface_id: String,
    ) -> Result<
        (
            Box<dyn ErasedMountedApplication>,
            Vec<AgentToRendererMessage>,
        ),
        ApplicationError,
    > {
        let (mounted, messages) = self.0.mount(surface_id)?;
        Ok((Box::new(mounted), messages))
    }

    #[cfg(feature = "function")]
    fn export_catalogs(&self) -> Result<Vec<Value>, ApplicationError> {
        self.0.export_catalogs()
    }
}

impl<S> ErasedMountedApplication for MountedApplication<S>
where
    S: Serialize + MaybeSend + MaybeSync + 'static,
{
    fn contains_surface(&self, surface_id: &str) -> bool {
        self.owns_surface(surface_id)
    }

    fn append_surface_ids(&self, output: &mut Vec<String>) {
        Self::append_surface_ids(self, output);
    }

    fn append_snapshots(&self, output: &mut Vec<AgentToRendererMessage>) {
        Self::append_snapshots(self, output);
    }

    #[cfg(feature = "function")]
    fn catalog_documents(&self) -> &[Value] {
        Self::catalog_documents(self)
    }

    fn handle_message(&mut self, message: RendererToAgentMessage) -> ApplicationFuture<'_> {
        Box::pin(Self::handle_message(self, message))
    }

    fn close_into(self: Box<Self>, output: &mut Vec<AgentToRendererMessage>) {
        Self::close_into(*self, output);
    }
}

pub fn derived_surface_id(parent_surface_id: &str, name: &str) -> Result<String, ApplicationError> {
    if name.is_empty() {
        return Err(ApplicationError::InvalidView(
            "An embedded application name cannot be empty".to_owned(),
        ));
    }
    let escaped = name.replace('~', "~0").replace('/', "~1");
    Ok(format!("{parent_surface_id}/{escaped}"))
}

#[cfg(feature = "function")]
#[derive(Default)]
pub struct CatalogDocuments(BTreeMap<String, Value>);

#[cfg(feature = "function")]
impl CatalogDocuments {
    pub fn extend(
        &mut self,
        documents: impl IntoIterator<Item = Value>,
    ) -> Result<(), ApplicationError> {
        for document in documents {
            let catalog_id = document
                .get("catalogId")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    ApplicationError::InvalidView(
                        "An exported catalog needs a string catalogId".to_owned(),
                    )
                })?;
            if let Some(existing) = self.0.get(catalog_id) {
                if existing != &document {
                    return Err(ApplicationError::InvalidView(format!(
                        "Catalog '{catalog_id}' has conflicting documents"
                    )));
                }
            } else {
                self.0.insert(catalog_id.to_owned(), document);
            }
        }
        Ok(())
    }

    pub fn into_vec(self) -> Vec<Value> {
        self.0.into_values().collect()
    }
}
