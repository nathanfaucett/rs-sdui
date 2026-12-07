#[cfg(feature = "function")]
use std::mem::take;
use std::{collections::BTreeSet, fmt, fmt::Write as _, sync::Arc};

use crate::app::embed::EmbedIdentity;
use crate::{Element, MaybeSend, MaybeSync, StateSlot, ViewScope};
#[cfg(feature = "function")]
use a2ui::CallAgentFunctionMessage;
#[cfg(not(feature = "function"))]
use a2ui::FunctionError;
use a2ui::{
    AgentToRendererMessage, CreateSurface, DataModel, DeleteSurface, FunctionResponse,
    RendererToAgentMessage,
};
use serde::Serialize;

use crate::ApplicationError;
#[cfg(feature = "function")]
use crate::function::error;

use serde_json::Value;

#[cfg(feature = "function")]
use super::command::{CollectedCommands, CommandRegistry};
#[cfg(feature = "function")]
use super::embed::CatalogDocuments;
use super::{
    data,
    embed::{ErasedMountedApplication, PendingEmbed},
    view::validate,
};

#[cfg(not(target_arch = "wasm32"))]
type View<S> = Arc<dyn Fn(ViewScope<S>) -> Element + Send + Sync>;
#[cfg(target_arch = "wasm32")]
type View<S> = Arc<dyn Fn(ViewScope<S>) -> Element>;

#[cfg_attr(
    not(feature = "function"),
    allow(dead_code, reason = "dynamic reconciliation requires command support")
)]
struct MountedChild {
    surface_id: String,
    dynamic_collection: Option<usize>,
    application: Box<dyn ErasedMountedApplication>,
}

type MountedChildren = Vec<MountedChild>;
type MountOutput = (MountedChildren, Vec<AgentToRendererMessage>);

/// Owns initial serializable state and a state-independent declarative template.
///
/// The template receives typed paths but no state or component identity. Mount
/// consumes this definition and supplies the surface identity.
pub struct Application<S> {
    catalog_id: String,
    state: S,
    view: View<S>,
}

impl<S: Clone> Clone for Application<S> {
    fn clone(&self) -> Self {
        Self {
            catalog_id: self.catalog_id.clone(),
            state: self.state.clone(),
            view: Arc::clone(&self.view),
        }
    }
}

impl<S: fmt::Debug> fmt::Debug for Application<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Application")
            .field("catalog_id", &self.catalog_id)
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

impl<S: Serialize + 'static> Application<S> {
    /// Creates an unmounted application from owned state and a pure template function.
    pub fn new<F, V>(catalog_id: impl Into<String>, state: S, view: F) -> Self
    where
        F: Fn(ViewScope<S>) -> V + MaybeSend + MaybeSync + 'static,
        V: Into<Element>,
    {
        Self {
            catalog_id: catalog_id.into(),
            state,
            view: Arc::new(move |scope| view(scope).into()),
        }
    }

    /// Places this application's native view and commands in a typed parent field.
    ///
    /// The parent field owns the child data. This application's standalone initial
    /// state is discarded rather than mounted or merged.
    #[must_use]
    pub fn inline<Parent>(self, slot: impl Into<StateSlot<Parent, S>>) -> Element
    where
        Parent: MaybeSend + MaybeSync + 'static,
        S: MaybeSend + MaybeSync,
    {
        let Self {
            catalog_id, view, ..
        } = self;
        let slot = slot.into();
        let path = slot.path().clone();
        let identity = inline_identity(&path.clone().into_string());
        let element = view(ViewScope::at(path));
        #[cfg(feature = "function")]
        let element = element.inline_commands(&slot, &identity);
        element.inline_scope(&identity, &catalog_id)
    }

    /// Places this application in an independent canonical child surface.
    #[must_use]
    pub fn embed(self, name: impl Into<EmbedIdentity>) -> Element
    where
        S: Clone + MaybeSend + MaybeSync,
    {
        Element::embedded(name.into(), self)
    }

    /// Exports the deterministic standard catalogs declared by the view hierarchy.
    ///
    /// # Errors
    ///
    /// Returns an error when command declarations conflict or target another state type.
    #[cfg(feature = "function")]
    pub fn export_catalogs(&self) -> Result<Vec<Value>, ApplicationError> {
        let parts = (self.view)(ViewScope::root()).into_parts();
        let collected = CollectedCommands::collect::<S>(parts.commands)?;
        let mut catalogs = CatalogDocuments::default();
        catalogs.extend(collected.catalogs)?;
        catalogs.extend_json(parts.catalog_documents)?;
        for embedded in &parts.embedded {
            catalogs.extend(embedded.export_catalogs()?)?;
        }
        Ok(catalogs.into_vec())
    }

    /// Materializes and validates the template once for the supplied surface.
    ///
    /// # Errors
    ///
    /// Returns an error without initial messages when state or the declarative
    /// template is invalid.
    #[cfg(not(feature = "function"))]
    pub fn mount(
        self,
        surface_id: impl Into<String>,
    ) -> Result<(MountedApplication<S>, Vec<AgentToRendererMessage>), ApplicationError> {
        let surface_id = surface_id.into();
        let data_model = serialize_state(&self.state)?;
        let mut parts = (self.view)(ViewScope::root()).into_parts();
        let resolved = parts.resolve_embedded(&surface_id, &data_model)?;
        let surface = CreateSurface::new(surface_id.clone(), self.catalog_id)
            .components(parts.components)
            .data_model(data_model);
        validate(&surface, &parts.references)?;
        let bindings = data::bindings(&surface);
        let (children, messages) =
            mount_children(resolved.pending, surface_id, surface.clone().into_message())?;
        let dynamic = resolved.dynamic;
        Ok((
            MountedApplication {
                surface,
                state: self.state,
                bindings,
                children,
                dynamic,
            },
            messages,
        ))
    }

    /// Materializes the template and installs its collected commands.
    ///
    /// # Errors
    ///
    /// Returns an error without initial messages when state, commands, or the view are invalid.
    #[cfg(feature = "function")]
    pub fn mount(
        self,
        surface_id: impl Into<String>,
    ) -> Result<(MountedApplication<S>, Vec<AgentToRendererMessage>), ApplicationError>
    where
        S: MaybeSend + MaybeSync,
    {
        let Self {
            catalog_id,
            state,
            view,
        } = self;
        let surface_id = surface_id.into();
        let data_model = serialize_state(&state)?;
        let mut parts = view(ViewScope::root()).into_parts();
        let resolved = parts.resolve_embedded(&surface_id, &data_model)?;
        let collected = CollectedCommands::collect::<S>(parts.commands)?;
        let local_catalogs = collected.catalogs.clone();
        let component_catalogs = parts.catalog_documents;
        let commands = collected.into_registry::<S>()?;
        let surface = CreateSurface::new(surface_id.clone(), catalog_id)
            .components(parts.components)
            .data_model(data_model);
        validate(&surface, &parts.references)?;
        let bindings = data::bindings(&surface);
        let (children, messages) =
            mount_children(resolved.pending, surface_id, surface.clone().into_message())?;
        let dynamic = resolved.dynamic;
        let mut catalogs = CatalogDocuments::default();
        catalogs.extend(local_catalogs)?;
        catalogs.extend_json(component_catalogs)?;
        for child in &children {
            catalogs.extend(child.application.catalog_documents().iter().cloned())?;
        }
        let catalogs = catalogs.into_vec();
        Ok((
            MountedApplication {
                surface,
                state,
                bindings,
                children,
                dynamic,
                commands,
                catalogs,
            },
            messages,
        ))
    }
}

/// A materialized application with fixed components and registered commands.
///
/// Only state and A2UI data-model messages change after mount.
#[must_use]
pub struct MountedApplication<S> {
    surface: CreateSurface,
    state: S,
    bindings: BTreeSet<String>,
    children: MountedChildren,
    #[cfg_attr(
        not(feature = "function"),
        allow(dead_code, reason = "dynamic reconciliation requires command support")
    )]
    dynamic: Vec<super::embed::DynamicEmbed>,
    #[cfg(feature = "function")]
    commands: Option<CommandRegistry<S>>,
    #[cfg(feature = "function")]
    catalogs: Vec<Value>,
}

impl<S: fmt::Debug> fmt::Debug for MountedApplication<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MountedApplication")
            .field("surface", &self.surface)
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

impl<S> MountedApplication<S> {
    #[must_use]
    pub const fn state(&self) -> &S {
        &self.state
    }

    /// Returns the standard catalog documents collected from the mounted view.
    #[must_use]
    pub fn catalog_documents(&self) -> &[Value] {
        #[cfg(feature = "function")]
        {
            &self.catalogs
        }
        #[cfg(not(feature = "function"))]
        {
            &[]
        }
    }

    /// Clones every live surface parent-before-child for a newly connected renderer.
    #[must_use]
    pub fn snapshot(&self) -> Vec<AgentToRendererMessage> {
        let mut messages = Vec::new();
        self.append_snapshots(&mut messages);
        messages
    }

    /// Consumes the hierarchy and deletes descendants before their parent.
    #[must_use]
    pub fn close(self) -> Vec<AgentToRendererMessage> {
        let mut messages = Vec::new();
        self.close_into(&mut messages);
        messages
    }

    pub(crate) fn owns_surface(&self, surface_id: &str) -> bool {
        self.surface.surface_id == surface_id
            || self
                .children
                .iter()
                .any(|child| child.application.contains_surface(surface_id))
    }

    pub(crate) fn append_surface_ids(&self, output: &mut Vec<String>) {
        output.push(self.surface.surface_id.clone());
        for child in &self.children {
            child.application.append_surface_ids(output);
        }
    }

    pub(crate) fn append_snapshots(&self, output: &mut Vec<AgentToRendererMessage>) {
        output.push(self.surface.clone().into_message());
        for child in &self.children {
            child.application.append_snapshots(output);
        }
    }

    pub(crate) fn close_into(self, output: &mut Vec<AgentToRendererMessage>) {
        for child in self.children {
            child.application.close_into(output);
        }
        output.push(DeleteSurface::new(self.surface.surface_id).into_message());
    }
}

impl<S: Serialize + 'static> MountedApplication<S> {
    /// Handles one standard renderer-to-agent message.
    ///
    /// Standard events, stale renderer-function responses, and renderer errors
    /// have no high-level state effect and return no messages. Authoritative
    /// behavior is registered through catalog commands.
    ///
    /// # Errors
    ///
    /// No current standard message variant returns an application error.
    /// Command failures use correlated standard function responses instead.
    #[allow(
        clippy::future_not_send,
        reason = "native handlers are Send when S is Send; WASM handlers are local"
    )]
    pub async fn handle_message(
        &mut self,
        message: RendererToAgentMessage,
    ) -> Result<Vec<AgentToRendererMessage>, ApplicationError> {
        let child = match &message {
            RendererToAgentMessage::CallAgentFunction(call) => {
                let surface_id = call.call_agent_function.surface_id();
                (surface_id != self.surface.surface_id)
                    .then(|| {
                        self.children
                            .iter()
                            .position(|child| child.application.contains_surface(surface_id))
                    })
                    .flatten()
            }
            _ => None,
        };
        if let Some(child) = child {
            return self.children[child]
                .application
                .handle_message(message)
                .await;
        }
        match message {
            RendererToAgentMessage::CallAgentFunction(call) => {
                #[cfg(feature = "function")]
                {
                    Ok(self.handle_command(call).await)
                }
                #[cfg(not(feature = "function"))]
                {
                    let function_call_id = call.call_agent_function.function_call_id().to_owned();
                    let name = &call.call_agent_function.call_function().name;
                    Ok(vec![
                        FunctionResponse::failure(
                            function_call_id,
                            FunctionError {
                                code: "UNKNOWN_FUNCTION".to_owned(),
                                message: format!(
                                    "Function '{name}' is not registered in the selected catalog"
                                ),
                            },
                        )
                        .into_agent_message(),
                    ])
                }
            }
            RendererToAgentMessage::Action(_)
            | RendererToAgentMessage::RendererFunctionResponse(_)
            | RendererToAgentMessage::Error(_) => Ok(Vec::new()),
        }
    }

    #[cfg(feature = "function")]
    #[allow(
        clippy::future_not_send,
        reason = "native handlers are Send when S is Send; WASM handlers are local"
    )]
    async fn handle_command(
        &mut self,
        message: CallAgentFunctionMessage,
    ) -> Vec<AgentToRendererMessage> {
        let function_call_id = message.call_agent_function.function_call_id().to_owned();
        match self.execute_command(&message).await {
            Ok(mut messages) => {
                messages.push(
                    FunctionResponse::success(function_call_id, Value::Null).into_agent_message(),
                );
                messages
            }
            Err(error) => {
                vec![FunctionResponse::failure(function_call_id, error).into_agent_message()]
            }
        }
    }

    #[cfg(feature = "function")]
    #[allow(
        clippy::future_not_send,
        reason = "native handlers are Send when S is Send; WASM handlers are local"
    )]
    async fn execute_command(
        &mut self,
        message: &CallAgentFunctionMessage,
    ) -> Result<Vec<AgentToRendererMessage>, a2ui::FunctionError> {
        if message.call_agent_function.surface_id() != self.surface.surface_id.as_str() {
            return Err(error::invalid_call(format!(
                "Function call targets surface {:?}, expected {:?}",
                message.call_agent_function.surface_id(),
                self.surface.surface_id
            )));
        }
        let previous_model = self
            .surface
            .data_model
            .clone()
            .ok_or_else(|| error::execution_error("the mounted surface has no data model"))?;
        let rollback = self
            .commands
            .as_ref()
            .ok_or_else(|| {
                error::unknown_function(&message.call_agent_function.call_function().name)
            })?
            .execute(message, &mut self.state)
            .await?;
        let next_model = match serialize_state(&self.state) {
            Ok(model) => model,
            Err(state_error) => {
                rollback.rollback(&mut self.state);
                return Err(error::execution_error(state_error.to_string()));
            }
        };
        let (deletions, creations) = match self.reconcile_dynamic(&next_model) {
            Ok(messages) => messages,
            Err(reconciliation_error) => {
                rollback.rollback(&mut self.state);
                return Err(error::execution_error(reconciliation_error.to_string()));
            }
        };
        let updates = data::updates(
            &self.surface.surface_id,
            &previous_model,
            &next_model,
            &self.bindings,
        )
        .into_iter()
        .map(a2ui::UpdateDataModel::into_message);
        self.surface.data_model = Some(next_model);
        Ok(deletions
            .into_iter()
            .chain(updates)
            .chain(creations)
            .collect())
    }

    #[cfg(feature = "function")]
    fn reconcile_dynamic(
        &mut self,
        model: &a2ui::DataModel,
    ) -> Result<(Vec<AgentToRendererMessage>, Vec<AgentToRendererMessage>), ApplicationError> {
        if self.dynamic.is_empty() {
            return Ok((Vec::new(), Vec::new()));
        }

        let parent_surface_id = self.surface.surface_id.clone();
        let mut desired = Vec::with_capacity(self.dynamic.len());
        for (collection_index, dynamic) in self.dynamic.iter().enumerate() {
            desired.push(dynamic.pending(&parent_surface_id, model, collection_index)?);
        }

        let mut live_ids = BTreeSet::from([parent_surface_id]);
        for child in &self.children {
            let mut ids = Vec::new();
            child.application.append_surface_ids(&mut ids);
            live_ids.extend(ids);
        }
        let mut desired_ids = BTreeSet::new();
        let mut retained_ids = BTreeSet::new();
        let mut new_children = Vec::new();
        let mut creations = Vec::new();

        for (collection_index, pending) in desired.into_iter().enumerate() {
            for pending in pending {
                if !desired_ids.insert(pending.surface_id.clone()) {
                    return Err(ApplicationError::InvalidView(format!(
                        "Surface ID {:?} is duplicated",
                        pending.surface_id
                    )));
                }
                if self.children.iter().any(|child| {
                    child.dynamic_collection == Some(collection_index)
                        && child.surface_id == pending.surface_id
                }) {
                    retained_ids.insert((collection_index, pending.surface_id));
                    continue;
                }
                if live_ids.contains(&pending.surface_id) {
                    return Err(ApplicationError::InvalidView(format!(
                        "Surface ID {:?} is duplicated",
                        pending.surface_id
                    )));
                }

                let child_surface_id = pending.surface_id.clone();
                let (child, child_messages) = pending.mount()?;
                let mut child_ids = Vec::new();
                child.append_surface_ids(&mut child_ids);
                for surface_id in child_ids {
                    if !live_ids.insert(surface_id.clone()) {
                        return Err(ApplicationError::InvalidView(format!(
                            "Surface ID {surface_id:?} is duplicated"
                        )));
                    }
                }
                creations.extend(child_messages);
                new_children.push(MountedChild {
                    surface_id: child_surface_id,
                    dynamic_collection: Some(collection_index),
                    application: child,
                });
            }
        }

        let mut deletions = Vec::new();
        let mut children = Vec::with_capacity(self.children.len() + new_children.len());
        for child in take(&mut self.children) {
            let retain = child.dynamic_collection.is_none_or(|collection_index| {
                retained_ids.contains(&(collection_index, child.surface_id.clone()))
            });
            if retain {
                children.push(child);
            } else {
                child.application.close_into(&mut deletions);
            }
        }
        children.extend(new_children);
        self.children = children;
        Ok((deletions, creations))
    }
}

fn mount_children(
    pending: Vec<PendingEmbed>,
    parent_surface_id: String,
    parent_message: AgentToRendererMessage,
) -> Result<MountOutput, ApplicationError> {
    let mut surface_ids = BTreeSet::from([parent_surface_id]);
    let mut children = Vec::with_capacity(pending.len());
    let mut messages = vec![parent_message];
    for pending in pending {
        if surface_ids.contains(&pending.surface_id) {
            return Err(ApplicationError::InvalidView(format!(
                "Surface ID {:?} is duplicated",
                pending.surface_id
            )));
        }
        let child_surface_id = pending.surface_id.clone();
        let dynamic_collection = pending.dynamic_collection;
        let (child, child_messages) = pending.mount()?;
        let mut child_ids = Vec::new();
        child.append_surface_ids(&mut child_ids);
        for surface_id in child_ids {
            if !surface_ids.insert(surface_id.clone()) {
                return Err(ApplicationError::InvalidView(format!(
                    "Surface ID {surface_id:?} is duplicated"
                )));
            }
        }
        messages.extend(child_messages);
        children.push(MountedChild {
            surface_id: child_surface_id,
            dynamic_collection,
            application: child,
        });
    }
    Ok((children, messages))
}

fn inline_identity(path: &str) -> String {
    path.bytes()
        .fold("inline_".to_owned(), |mut identity, byte| {
            write!(identity, "{byte:02x}").expect("writing to a string cannot fail");
            identity
        })
}

fn serialize_state<S: Serialize>(state: &S) -> Result<DataModel, ApplicationError> {
    serde_json::to_value(state)
        .and_then(serde_json::from_value::<DataModel>)
        .map_err(|error| {
            ApplicationError::InvalidState(format!(
                "state must serialize to a root data-model object: {error}"
            ))
        })
}
