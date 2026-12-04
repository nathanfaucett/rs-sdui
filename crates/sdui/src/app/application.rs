use std::{collections::BTreeSet, fmt, fmt::Write as _};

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
use super::{data, view::validate};

#[cfg(not(target_arch = "wasm32"))]
type View<S> = Box<dyn Fn(ViewScope<S>) -> Element + Send + Sync>;
#[cfg(target_arch = "wasm32")]
type View<S> = Box<dyn Fn(ViewScope<S>) -> Element>;

/// Owns initial serializable state and a state-independent declarative template.
///
/// The template receives typed paths but no state or component identity. Mount
/// consumes this definition and supplies the surface identity.
#[must_use]
pub struct Application<S> {
    catalog_id: String,
    state: S,
    view: View<S>,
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
            view: Box::new(move |scope| view(scope).into()),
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
        element.inline_scope(identity, &catalog_id)
    }

    /// Exports the deterministic standard catalogs declared by the view.
    ///
    /// # Errors
    ///
    /// Returns an error when command declarations conflict or target another state type.
    #[cfg(feature = "function")]
    pub fn export_catalogs(&self) -> Result<Vec<Value>, ApplicationError> {
        let parts = (self.view)(ViewScope::root()).into_parts();
        Ok(CollectedCommands::collect::<S>(parts.commands)?.catalogs)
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
        let data_model = serialize_state(&self.state)?;
        let parts = (self.view)(ViewScope::root()).into_parts();
        let surface = CreateSurface::new(surface_id, self.catalog_id)
            .components(parts.components)
            .data_model(data_model);
        validate(&surface, &parts.references)?;
        let bindings = data::bindings(&surface);
        let messages = vec![surface.clone().into_message()];
        Ok((
            MountedApplication {
                surface,
                state: self.state,
                bindings,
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
        let data_model = serialize_state(&state)?;
        let parts = view(ViewScope::root()).into_parts();
        let collected = CollectedCommands::collect::<S>(parts.commands)?;
        let catalogs = collected.catalogs.clone();
        let commands = collected.into_registry::<S>()?;
        let surface = CreateSurface::new(surface_id, catalog_id)
            .components(parts.components)
            .data_model(data_model);
        validate(&surface, &parts.references)?;
        let bindings = data::bindings(&surface);
        let messages = vec![surface.clone().into_message()];
        Ok((
            MountedApplication {
                surface,
                state,
                bindings,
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

    /// Clones the fixed components and current data for a newly connected renderer.
    #[must_use]
    pub fn snapshot(&self) -> AgentToRendererMessage {
        self.surface.clone().into_message()
    }

    /// Consumes the mounted runtime and deletes its mount-selected surface.
    #[must_use]
    pub fn close(self) -> Vec<AgentToRendererMessage> {
        vec![DeleteSurface::new(self.surface.surface_id).into_message()]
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
        let messages = data::updates(
            &self.surface.surface_id,
            &previous_model,
            &next_model,
            &self.bindings,
        )
        .into_iter()
        .map(a2ui::UpdateDataModel::into_message)
        .collect();
        self.surface.data_model = Some(next_model);
        Ok(messages)
    }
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
