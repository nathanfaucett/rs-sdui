use std::{collections::BTreeSet, fmt};

use crate::{Element, MaybeSend, MaybeSync};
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
use crate::function::{CatalogSet, error};
#[cfg(feature = "function")]
use serde::de::DeserializeOwned;
#[cfg(feature = "function")]
use serde_json::Value;

#[cfg(feature = "function")]
use super::command::{CollectedCommands, CommandRegistry};
use super::{data, view::validate};

#[cfg(not(target_arch = "wasm32"))]
type View = Box<dyn Fn() -> Element + Send + Sync>;
#[cfg(target_arch = "wasm32")]
type View = Box<dyn Fn() -> Element>;

/// Owns initial serializable state and a state-independent declarative template.
///
/// The template receives no state or component identity. Mount consumes this
/// definition and supplies the surface identity.
#[must_use]
pub struct Application<S> {
    catalog_id: String,
    state: S,
    view: View,
    #[cfg(feature = "function")]
    commands: Option<CommandRegistry<S>>,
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
        F: Fn() -> V + MaybeSend + MaybeSync + 'static,
        V: Into<Element>,
    {
        Self {
            catalog_id: catalog_id.into(),
            state,
            view: Box::new(move || view().into()),
            #[cfg(feature = "function")]
            commands: None,
        }
    }

    /// Adds the catalogs used to validate and register application commands.
    #[cfg(feature = "function")]
    pub fn with_catalogs(mut self, catalogs: CatalogSet) -> Self {
        self.commands = Some(CommandRegistry::new(catalogs));
        self
    }

    /// Registers a generated pure command transition.
    ///
    /// # Errors
    ///
    /// Returns an error when the command is absent, duplicated, or not a void command.
    #[cfg(feature = "function")]
    #[doc(hidden)]
    pub fn register_command<A, F, R>(
        &mut self,
        catalog_id: &str,
        name: &str,
        handler: F,
    ) -> Result<(), a2ui::FunctionError>
    where
        A: DeserializeOwned + 'static,
        S: MaybeSend + MaybeSync,
        F: Fn(&S, A) -> R + MaybeSend + MaybeSync + 'static,
        R: crate::IntoActionResult<S> + MaybeSend,
    {
        self.commands
            .as_mut()
            .ok_or_else(|| error::invalid_call("Add command catalogs before registering commands"))?
            .register(catalog_id, name, handler)
    }

    /// Registers a generated asynchronous command effect.
    ///
    /// # Errors
    ///
    /// Returns an error when the command is absent, duplicated, or not a void command.
    #[cfg(feature = "function")]
    #[doc(hidden)]
    pub fn register_command_effect<A, F>(
        &mut self,
        catalog_id: &str,
        name: &str,
        handler: F,
    ) -> Result<(), a2ui::FunctionError>
    where
        A: DeserializeOwned + 'static,
        S: MaybeSend + MaybeSync,
        F: Fn(&S, A) -> crate::Effect<S> + MaybeSend + MaybeSync + 'static,
    {
        self.commands
            .as_mut()
            .ok_or_else(|| error::invalid_call("Add command catalogs before registering commands"))?
            .register_effect(catalog_id, name, handler)
    }

    /// Exports the deterministic standard catalogs declared by the view.
    ///
    /// # Errors
    ///
    /// Returns an error when command declarations conflict or target another state type.
    #[cfg(feature = "function")]
    pub fn export_catalogs(&self) -> Result<Vec<Value>, ApplicationError> {
        let parts = (self.view)().into_parts();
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
        let parts = (self.view)().into_parts();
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
            commands,
        } = self;
        let data_model = serialize_state(&state)?;
        let parts = view().into_parts();
        let collected = CollectedCommands::collect::<S>(parts.commands)?.into_registry::<S>()?;
        let commands = match (commands, collected) {
            (Some(_), Some(_)) => {
                return Err(ApplicationError::InvalidView(
                    "Imported and view-defined command registries cannot be combined".to_owned(),
                ));
            }
            (None, collected) => collected,
            (commands, None) => commands,
        };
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
        let next_state = self
            .commands
            .as_ref()
            .ok_or_else(|| {
                error::unknown_function(&message.call_agent_function.call_function().name)
            })?
            .execute(message, &self.state)
            .await?;
        let next_model = serialize_state(&next_state)
            .map_err(|state_error| error::execution_error(state_error.to_string()))?;
        let previous_model = self
            .surface
            .data_model
            .as_ref()
            .ok_or_else(|| error::execution_error("the mounted surface has no data model"))?;
        let messages = data::updates(
            &self.surface.surface_id,
            previous_model,
            &next_model,
            &self.bindings,
        )
        .into_iter()
        .map(a2ui::UpdateDataModel::into_message)
        .collect();
        self.surface.data_model = Some(next_model);
        self.state = next_state;
        Ok(messages)
    }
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
