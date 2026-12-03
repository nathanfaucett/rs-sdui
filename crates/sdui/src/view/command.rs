use std::{
    any::{Any, TypeId, type_name},
    fmt,
    marker::PhantomData,
    pin::Pin,
    sync::Arc,
};

use a2ui::{FunctionCall, FunctionError};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{Action, Effect, IntoActionResult, MaybeSend, MaybeSync, function::error};

/// Identity and documentation shared by commands in one application catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogDefinition {
    id: &'static str,
    title: &'static str,
}

impl CatalogDefinition {
    #[must_use]
    pub const fn new(id: &'static str, title: &'static str) -> Self {
        Self { id, title }
    }

    #[must_use]
    pub const fn id(self) -> &'static str {
        self.id
    }

    #[must_use]
    pub const fn title(self) -> &'static str {
        self.title
    }
}

/// A Rust-defined application command and its typed view-call builders.
pub trait Command: DeserializeOwned + Sized + 'static {
    const CATALOG: CatalogDefinition;
    const NAME: &'static str;
    const DESCRIPTION: &'static str;

    #[doc(hidden)]
    fn arguments_schema() -> Value;
}

/// A scalar string enum accepted by a Rust-defined command.
pub trait CommandValue: Sized {
    #[doc(hidden)]
    fn schema() -> Value;

    #[doc(hidden)]
    fn into_value(self) -> Value;
}

#[cfg(not(target_arch = "wasm32"))]
pub type ErasedState = Box<dyn Any + Send>;
#[cfg(target_arch = "wasm32")]
pub type ErasedState = Box<dyn Any>;

#[cfg(not(target_arch = "wasm32"))]
type ErasedFuture =
    Pin<Box<dyn Future<Output = Result<ErasedState, FunctionError>> + Send + 'static>>;
#[cfg(target_arch = "wasm32")]
type ErasedFuture = Pin<Box<dyn Future<Output = Result<ErasedState, FunctionError>> + 'static>>;

#[cfg(not(target_arch = "wasm32"))]
pub type ErasedCallback = Arc<dyn Fn(&dyn Any, Value) -> ErasedFuture + Send + Sync + 'static>;
#[cfg(target_arch = "wasm32")]
pub type ErasedCallback = Arc<dyn Fn(&dyn Any, Value) -> ErasedFuture + 'static>;

/// Type-erased registration data retained by a declarative view.
#[derive(Clone)]
pub struct CommandRegistration {
    pub(crate) callback: ErasedCallback,
    inner: Arc<RegistrationInner>,
}

struct RegistrationInner {
    catalog: CatalogDefinition,
    name: &'static str,
    description: &'static str,
    arguments: Value,
    state_type: TypeId,
    state_name: &'static str,
}

impl CommandRegistration {
    fn new<S, A>(callback: ErasedCallback) -> Self
    where
        S: 'static,
        A: Command,
    {
        Self {
            callback,
            inner: Arc::new(RegistrationInner {
                catalog: A::CATALOG,
                name: A::NAME,
                description: A::DESCRIPTION,
                arguments: A::arguments_schema(),
                state_type: TypeId::of::<S>(),
                state_name: type_name::<S>(),
            }),
        }
    }

    pub(crate) fn identity(&self) -> usize {
        Arc::as_ptr(&self.inner) as usize
    }

    pub(crate) fn catalog(&self) -> CatalogDefinition {
        self.inner.catalog
    }

    pub(crate) fn name(&self) -> &'static str {
        self.inner.name
    }

    pub(crate) fn state_type(&self) -> TypeId {
        self.inner.state_type
    }

    pub(crate) fn state_name(&self) -> &'static str {
        self.inner.state_name
    }

    pub(crate) fn function_schema(&self) -> Value {
        let mut required = vec![Value::String("@call".to_owned())];
        if self
            .inner
            .arguments
            .get("required")
            .and_then(Value::as_array)
            .is_some_and(|required| !required.is_empty())
        {
            required.push(Value::String("args".to_owned()));
        }
        serde_json::json!({
            "type": "object",
            "description": self.inner.description,
            "returnType": "void",
            "properties": {
                "@call": {"const": self.inner.name},
                "catalogId": {"type": "string"},
                "args": self.inner.arguments,
            },
            "required": required,
            "unevaluatedProperties": false,
            "allowedCallers": "rendererOrAgent"
        })
    }
}

impl fmt::Debug for CommandRegistration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommandRegistration")
            .field("catalog_id", &self.inner.catalog.id())
            .field("name", &self.inner.name)
            .field("state", &self.inner.state_name)
            .finish_non_exhaustive()
    }
}

/// A clonable typed command behavior owned by a view.
pub struct CommandHandler<S, A> {
    registration: CommandRegistration,
    marker: PhantomData<fn(&S, A)>,
}

impl<S, A> Clone for CommandHandler<S, A> {
    fn clone(&self) -> Self {
        Self {
            registration: self.registration.clone(),
            marker: PhantomData,
        }
    }
}

impl<S, A> fmt::Debug for CommandHandler<S, A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommandHandler")
            .field("registration", &self.registration)
            .finish()
    }
}

impl<S, A: Command> CommandHandler<S, A> {
    #[doc(hidden)]
    pub fn pure<F, R>(handler: F) -> Self
    where
        S: MaybeSend + MaybeSync + 'static,
        F: Fn(&S, A) -> R + MaybeSend + MaybeSync + 'static,
        R: IntoActionResult<S> + MaybeSend,
    {
        let name = A::NAME;
        let callback: ErasedCallback = Arc::new(move |state, value| {
            let state = state
                .downcast_ref::<S>()
                .expect("command state type was checked during collection");
            let result = serde_json::from_value(value)
                .map_err(|_error| {
                    error::invalid_call(format!(
                        "Function '{name}' arguments do not match the command type"
                    ))
                })
                .and_then(|arguments| {
                    handler(state, arguments)
                        .into_action_result()
                        .map_err(|error| error::execution_error(error.to_string()))
                });
            Box::pin(async move { result.map(|state| Box::new(state) as ErasedState) })
        });
        Self {
            registration: CommandRegistration::new::<S, A>(callback),
            marker: PhantomData,
        }
    }

    #[doc(hidden)]
    pub fn effect<F>(handler: F) -> Self
    where
        S: MaybeSend + MaybeSync + 'static,
        F: Fn(&S, A) -> Effect<S> + MaybeSend + MaybeSync + 'static,
    {
        let name = A::NAME;
        let callback: ErasedCallback = Arc::new(move |state, value| {
            let state = state
                .downcast_ref::<S>()
                .expect("command state type was checked during collection");
            let effect = serde_json::from_value(value)
                .map(|arguments| handler(state, arguments))
                .map_err(|_error| {
                    error::invalid_call(format!(
                        "Function '{name}' arguments do not match the command type"
                    ))
                });
            Box::pin(async move {
                let state = effect?
                    .run()
                    .await
                    .map_err(|error| error::execution_error(error.to_string()))?;
                Ok(Box::new(state) as ErasedState)
            })
        });
        Self {
            registration: CommandRegistration::new::<S, A>(callback),
            marker: PhantomData,
        }
    }

    /// Starts a typed standard function call for this handler.
    #[doc(hidden)]
    #[must_use]
    pub fn call_builder(&self, call: FunctionCall) -> CommandCall<S, A> {
        CommandCall {
            handler: self.clone(),
            call,
        }
    }
}

impl<S, A> From<CommandHandler<S, A>> for CommandRegistration {
    fn from(value: CommandHandler<S, A>) -> Self {
        value.registration
    }
}

impl<S, A> From<&CommandHandler<S, A>> for CommandRegistration {
    fn from(value: &CommandHandler<S, A>) -> Self {
        value.registration.clone()
    }
}

/// A typed command call with optional fluent arguments.
pub struct CommandCall<S, A> {
    handler: CommandHandler<S, A>,
    call: FunctionCall,
}

impl<S, A> Clone for CommandCall<S, A> {
    fn clone(&self) -> Self {
        Self {
            handler: self.handler.clone(),
            call: self.call.clone(),
        }
    }
}

impl<S, A> fmt::Debug for CommandCall<S, A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommandCall")
            .field("handler", &self.handler)
            .field("call", &self.call)
            .finish()
    }
}

impl<S, A> CommandCall<S, A> {
    #[doc(hidden)]
    #[must_use]
    pub fn arg(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.call = self.call.arg(name, value);
        self
    }
}

impl<S, A> From<CommandCall<S, A>> for Action {
    fn from(value: CommandCall<S, A>) -> Self {
        Self::with_registration(value.call.into(), value.handler.registration)
    }
}
