use std::error::Error;

#[cfg(feature = "function")]
use crate::CommandRegistration;

#[cfg(not(target_arch = "wasm32"))]
pub type BoxError = Box<dyn Error + Send + Sync>;
#[cfg(target_arch = "wasm32")]
pub type BoxError = Box<dyn Error>;

/// The next state or a command error. Use `?` for ordinary Rust errors.
pub type ActionResult<S> = Result<S, BoxError>;

/// Converts an infallible or fallible value into the next state.
pub trait IntoActionResult<S> {
    /// Converts the transition result.
    ///
    /// # Errors
    ///
    /// Returns the command error unchanged.
    fn into_action_result(self) -> ActionResult<S>;
}

impl<S> IntoActionResult<S> for S {
    fn into_action_result(self) -> ActionResult<S> {
        Ok(self)
    }
}

impl<S> IntoActionResult<S> for ActionResult<S> {
    fn into_action_result(self) -> Self {
        self
    }
}

/// A standard wire action with optional Rust command registration data.
#[derive(Clone, Debug)]
pub struct Action {
    pub(crate) wire: a2ui::Action,
    #[cfg(feature = "function")]
    pub(crate) registration: Option<CommandRegistration>,
}

impl Action {
    #[cfg(feature = "function")]
    pub(crate) const fn with_registration(
        wire: a2ui::Action,
        registration: CommandRegistration,
    ) -> Self {
        Self {
            wire,
            registration: Some(registration),
        }
    }
}

impl From<a2ui::Action> for Action {
    fn from(wire: a2ui::Action) -> Self {
        Self {
            wire,
            #[cfg(feature = "function")]
            registration: None,
        }
    }
}

impl From<a2ui::Event> for Action {
    fn from(value: a2ui::Event) -> Self {
        a2ui::Action::from(value).into()
    }
}

impl From<a2ui::FunctionCall> for Action {
    fn from(value: a2ui::FunctionCall) -> Self {
        a2ui::Action::from(value).into()
    }
}

impl From<Action> for a2ui::Action {
    fn from(value: Action) -> Self {
        value.wire
    }
}

impl From<Action> for serde_json::Value {
    fn from(value: Action) -> Self {
        value.wire.into()
    }
}
