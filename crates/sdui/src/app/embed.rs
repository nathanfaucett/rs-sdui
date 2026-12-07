#[cfg(feature = "function")]
use std::collections::BTreeMap;
use std::{fmt, pin::Pin, sync::Arc};

use a2ui::{AgentToRendererMessage, DataBinding, DataModel, RendererToAgentMessage};
use serde::Serialize;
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

/// A static embed name or a typed string path within a collection item.
#[derive(Clone, Debug)]
pub enum EmbedIdentity {
    Name(String),
    Item(DataBinding),
}

impl From<String> for EmbedIdentity {
    fn from(value: String) -> Self {
        Self::Name(value)
    }
}

impl From<&str> for EmbedIdentity {
    fn from(value: &str) -> Self {
        Self::Name(value.to_owned())
    }
}

impl From<DataBinding> for EmbedIdentity {
    fn from(value: DataBinding) -> Self {
        Self::Item(value)
    }
}

pub struct EmbeddedApplication {
    pub name: EmbedIdentity,
    pub host_component_id: String,
    pub collection_path: Option<String>,
    application: Arc<dyn ErasedApplication>,
}

impl fmt::Debug for EmbeddedApplication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EmbeddedApplication")
            .field("name", &self.name)
            .field("host_component_id", &self.host_component_id)
            .field("collection_path", &self.collection_path)
            .finish_non_exhaustive()
    }
}

impl EmbeddedApplication {
    pub fn new<S>(name: EmbedIdentity, application: Application<S>) -> Self
    where
        S: Clone + Serialize + MaybeSend + MaybeSync + 'static,
    {
        Self {
            name,
            host_component_id: String::new(),
            collection_path: None,
            application: Arc::new(ApplicationDefinition(application)),
        }
    }

    pub(crate) fn into_static_pending(
        self,
        parent_surface_id: &str,
    ) -> Result<PendingEmbed, ApplicationError> {
        let EmbedIdentity::Name(name) = self.name else {
            return Err(ApplicationError::InvalidView(
                "A static embed needs a stable name".to_owned(),
            ));
        };
        let surface_id = derived_surface_id(parent_surface_id, &name)?;
        Ok(PendingEmbed::new(surface_id, self.application, None))
    }

    #[cfg(feature = "function")]
    pub fn export_catalogs(&self) -> Result<Vec<Value>, ApplicationError> {
        self.application.export_catalogs()
    }
}

pub struct DynamicEmbed {
    collection_path: String,
    item_path: String,
    application: Arc<dyn ErasedApplication>,
}

impl DynamicEmbed {
    pub(crate) fn new(embedded: EmbeddedApplication) -> Result<Self, ApplicationError> {
        let EmbedIdentity::Item(binding) = embedded.name else {
            return Err(ApplicationError::InvalidView(
                "A dynamic embed needs a typed item string path".to_owned(),
            ));
        };
        if binding.path.starts_with('/') {
            return Err(ApplicationError::InvalidView(
                "An embedded collection identity must use a relative item path".to_owned(),
            ));
        }
        let collection_path = embedded.collection_path.ok_or_else(|| {
            ApplicationError::InvalidView(
                "A typed item embed identity must be declared inside a collection template"
                    .to_owned(),
            )
        })?;
        Ok(Self {
            collection_path,
            item_path: binding.path,
            application: embedded.application,
        })
    }

    pub(crate) fn pending(
        &self,
        parent_surface_id: &str,
        model: &DataModel,
        collection_index: usize,
    ) -> Result<Vec<PendingEmbed>, ApplicationError> {
        let model = Value::Object(model.0.clone());
        let items = model
            .pointer(&self.collection_path)
            .and_then(Value::as_array)
            .ok_or_else(|| {
                ApplicationError::InvalidView(format!(
                    "Embedded collection path {:?} must select an array",
                    self.collection_path
                ))
            })?;
        items
            .iter()
            .map(|item| {
                let identity = if self.item_path.is_empty() {
                    item.as_str()
                } else {
                    item.pointer(&format!("/{}", self.item_path))
                        .and_then(Value::as_str)
                }
                .ok_or_else(|| {
                    ApplicationError::InvalidView(format!(
                        "Embedded identity path {:?} must select a string in every item of {:?}",
                        self.item_path, self.collection_path
                    ))
                })?;
                if identity.is_empty() || identity.contains(['~', '/']) {
                    return Err(ApplicationError::InvalidView(
                        "A dynamic embedded identity must be non-empty and cannot contain '~' or '/'"
                            .to_owned(),
                    ));
                }
                let surface_id = derived_surface_id(parent_surface_id, identity)?;
                Ok(PendingEmbed::new(
                    surface_id,
                    Arc::clone(&self.application),
                    Some(collection_index),
                ))
            })
            .collect()
    }
}

#[derive(Default)]
pub struct ResolvedEmbeds {
    pub pending: Vec<PendingEmbed>,
    pub dynamic: Vec<DynamicEmbed>,
}

pub struct PendingEmbed {
    pub surface_id: String,
    pub dynamic_collection: Option<usize>,
    application: Arc<dyn ErasedApplication>,
}

impl PendingEmbed {
    pub(crate) const fn new(
        surface_id: String,
        application: Arc<dyn ErasedApplication>,
        dynamic_collection: Option<usize>,
    ) -> Self {
        Self {
            surface_id,
            dynamic_collection,
            application,
        }
    }

    pub(crate) fn mount(
        self,
    ) -> Result<
        (
            Box<dyn ErasedMountedApplication>,
            Vec<AgentToRendererMessage>,
        ),
        ApplicationError,
    > {
        self.application.mount(self.surface_id)
    }
}

struct ApplicationDefinition<S>(Application<S>);

#[cfg(not(target_arch = "wasm32"))]
pub trait ErasedApplication: Send + Sync {
    fn mount(
        &self,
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
pub trait ErasedApplication {
    fn mount(
        &self,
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
    S: Clone + Serialize + MaybeSend + MaybeSync + 'static,
{
    fn mount(
        &self,
        surface_id: String,
    ) -> Result<
        (
            Box<dyn ErasedMountedApplication>,
            Vec<AgentToRendererMessage>,
        ),
        ApplicationError,
    > {
        let (mounted, messages) = self.0.clone().mount(surface_id)?;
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
    pub fn extend_json(
        &mut self,
        documents: impl IntoIterator<Item = &'static str>,
    ) -> Result<(), ApplicationError> {
        for document in documents {
            let document = serde_json::from_str(document).map_err(|error| {
                ApplicationError::InvalidView(format!(
                    "An exported component catalog is not valid JSON: {error}"
                ))
            })?;
            self.extend([document])?;
        }
        Ok(())
    }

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
