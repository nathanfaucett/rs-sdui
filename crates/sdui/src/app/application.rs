use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

use crate::view::action::Handler;
use crate::{Element, MaybeSend, MaybeSync};
use a2ui::{ActionMessage, AgentToRendererMessage, CreateSurface, DataModel, DeleteSurface};
use serde::Serialize;

use crate::ApplicationError;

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
        }
    }

    /// Materializes and validates the template once for the supplied surface.
    ///
    /// # Errors
    ///
    /// Returns an error without initial messages when state, callbacks, or the
    /// declarative template are invalid.
    pub fn mount(
        self,
        surface_id: impl Into<String>,
    ) -> Result<(MountedApplication<S>, Vec<AgentToRendererMessage>), ApplicationError> {
        let Self {
            catalog_id,
            state,
            view,
        } = self;
        let data_model = serialize_state(&state)?;
        let parts = view().into_parts();
        let mut handlers = BTreeMap::new();
        for (source_component_id, handler) in parts.handlers {
            let (event, handler) = handler.into_handler::<S>().map_err(|event| {
                ApplicationError::InvalidView(format!(
                    "action {:?} has a handler for another state type",
                    event.name
                ))
            })?;
            let key = (source_component_id.clone(), event.name.clone());
            if handlers.insert(key, handler).is_some() {
                return Err(ApplicationError::InvalidView(format!(
                    "action {:?} has duplicate handlers on component {source_component_id:?}",
                    event.name
                )));
            }
        }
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
                handlers,
                bindings,
            },
            messages,
        ))
    }
}

/// A materialized application with fixed components and callbacks.
///
/// Only state and A2UI data-model messages change after mount.
#[must_use]
pub struct MountedApplication<S> {
    surface: CreateSurface,
    state: S,
    handlers: BTreeMap<(String, String), Handler<S>>,
    bindings: BTreeSet<String>,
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
    /// Runs the fixed callback matching the action source component and event name.
    ///
    /// # Errors
    ///
    /// Returns an error without committing state for a wrong surface, unknown or
    /// failed action, or invalid next-state serialization.
    #[allow(
        clippy::future_not_send,
        reason = "native handlers are Send when S is Send; WASM handlers are local"
    )]
    pub async fn handle(
        &mut self,
        message: ActionMessage,
    ) -> Result<Vec<AgentToRendererMessage>, ApplicationError> {
        let Self {
            surface,
            state,
            handlers,
            bindings,
        } = self;
        if message.action.surface_id != surface.surface_id {
            return Err(ApplicationError::UnexpectedSurface {
                expected: surface.surface_id.clone(),
                actual: message.action.surface_id,
            });
        }

        let name = message.action.name.clone();
        let source_component_id = message.action.source_component_id.clone();
        let key = (source_component_id.clone(), name.clone());
        let handler = handlers.get(&key).ok_or_else(|| {
            ApplicationError::InvalidAction(format!(
                "unknown action {name:?} from component {source_component_id:?}"
            ))
        })?;
        let next_state = handler
            .run(state, message.action)
            .await
            .map_err(|error| ApplicationError::InvalidAction(error.to_string()))?;
        let next_model = serialize_state(&next_state)?;
        let previous_model = surface.data_model.as_ref().ok_or_else(|| {
            ApplicationError::InvalidState("the mounted surface has no data model".to_owned())
        })?;
        let messages = data::updates(&surface.surface_id, previous_model, &next_model, bindings)
            .into_iter()
            .map(a2ui::UpdateDataModel::into_message)
            .collect();
        surface.data_model = Some(next_model);
        *state = next_state;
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
