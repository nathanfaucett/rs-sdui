use std::{collections::HashMap, fmt, pin::Pin};

use a2ui::{CallAgentFunctionMessage, FunctionError};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{
    Effect, IntoActionResult, MaybeSend, MaybeSync,
    function::{AllowedCallers, CatalogSet, ReturnType, error},
};

#[cfg(not(target_arch = "wasm32"))]
type CommandFuture<'a, S> = Pin<Box<dyn Future<Output = Result<S, FunctionError>> + Send + 'a>>;
#[cfg(target_arch = "wasm32")]
type CommandFuture<'a, S> = Pin<Box<dyn Future<Output = Result<S, FunctionError>> + 'a>>;

#[cfg(not(target_arch = "wasm32"))]
type Callback<S> = Box<dyn Fn(&S, Value) -> CommandFuture<'_, S> + Send + Sync + 'static>;
#[cfg(target_arch = "wasm32")]
type Callback<S> = Box<dyn Fn(&S, Value) -> CommandFuture<'_, S> + 'static>;

pub struct CommandRegistry<S> {
    catalogs: CatalogSet,
    handlers: HashMap<(String, String), CommandHandler<S>>,
}

impl<S> CommandRegistry<S> {
    pub fn new(catalogs: CatalogSet) -> Self {
        Self {
            catalogs,
            handlers: HashMap::new(),
        }
    }

    pub fn register<A, F, R>(
        &mut self,
        catalog_id: &str,
        name: &str,
        handler: F,
    ) -> Result<(), FunctionError>
    where
        A: DeserializeOwned + 'static,
        S: MaybeSend + MaybeSync + 'static,
        F: Fn(&S, A) -> R + MaybeSend + MaybeSync + 'static,
        R: IntoActionResult<S> + MaybeSend,
    {
        self.check_registration(catalog_id, name)?;
        self.handlers.insert(
            (catalog_id.to_owned(), name.to_owned()),
            CommandHandler::action(name.to_owned(), handler),
        );
        Ok(())
    }

    pub fn register_effect<A, F>(
        &mut self,
        catalog_id: &str,
        name: &str,
        handler: F,
    ) -> Result<(), FunctionError>
    where
        A: DeserializeOwned + 'static,
        S: MaybeSend + MaybeSync + 'static,
        F: Fn(&S, A) -> Effect<S> + MaybeSend + MaybeSync + 'static,
    {
        self.check_registration(catalog_id, name)?;
        self.handlers.insert(
            (catalog_id.to_owned(), name.to_owned()),
            CommandHandler::effect(name.to_owned(), handler),
        );
        Ok(())
    }

    #[allow(
        clippy::future_not_send,
        reason = "native handlers are Send when S is Send; WASM handlers are local"
    )]
    pub async fn execute(
        &self,
        message: &CallAgentFunctionMessage,
        state: &S,
    ) -> Result<S, FunctionError> {
        let call = &message.call_agent_function;
        self.catalogs.validate_agent_call(call.call_function())?;
        let function_call = call.call_function();
        let catalog_id = function_call
            .catalog_id
            .as_deref()
            .ok_or_else(|| error::invalid_call("Function call requires an explicit catalogId"))?;
        let handler = self
            .handlers
            .get(&(catalog_id.to_owned(), function_call.name.clone()))
            .ok_or_else(|| error::unknown_function(&function_call.name))?;
        handler
            .run(state, Value::Object(function_call.args.clone()))
            .await
    }

    fn check_registration(&self, catalog_id: &str, name: &str) -> Result<(), FunctionError> {
        let definition = self
            .catalogs
            .get(catalog_id)
            .and_then(|catalog| catalog.function(name))
            .ok_or_else(|| error::unknown_function(name))?;
        if definition.allowed_callers == AllowedCallers::AgentOnly {
            return Err(error::invalid_call(format!(
                "Function '{name}' cannot be called by the renderer"
            )));
        }
        if definition.return_type != ReturnType::Void {
            return Err(error::invalid_call(format!(
                "Application command '{name}' must declare returnType 'void'"
            )));
        }
        if self
            .handlers
            .contains_key(&(catalog_id.to_owned(), name.to_owned()))
        {
            return Err(error::error(
                error::DUPLICATE,
                format!("Function '{name}' already has a registered handler"),
            ));
        }
        Ok(())
    }
}

impl<S> fmt::Debug for CommandRegistry<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommandRegistry")
            .field("catalogs", &self.catalogs)
            .field("handlers", &self.handlers.keys())
            .finish()
    }
}

struct CommandHandler<S> {
    callback: Callback<S>,
}

impl<S> CommandHandler<S> {
    fn action<A, F, R>(name: String, handler: F) -> Self
    where
        A: DeserializeOwned + 'static,
        S: MaybeSend + MaybeSync + 'static,
        F: Fn(&S, A) -> R + MaybeSend + MaybeSync + 'static,
        R: IntoActionResult<S> + MaybeSend,
    {
        Self {
            callback: Box::new(move |state, value| {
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
                Box::pin(async move { result })
            }),
        }
    }

    fn effect<A, F>(name: String, handler: F) -> Self
    where
        A: DeserializeOwned + 'static,
        S: MaybeSend + MaybeSync + 'static,
        F: Fn(&S, A) -> Effect<S> + MaybeSend + MaybeSync + 'static,
    {
        Self {
            callback: Box::new(move |state, value| {
                let effect = serde_json::from_value(value)
                    .map(|arguments| handler(state, arguments))
                    .map_err(|_error| {
                        error::invalid_call(format!(
                            "Function '{name}' arguments do not match the command type"
                        ))
                    });
                Box::pin(async move {
                    effect?
                        .run()
                        .await
                        .map_err(|error| error::execution_error(error.to_string()))
                })
            }),
        }
    }

    #[allow(
        clippy::future_not_send,
        reason = "native handlers are Send when S is Send; WASM handlers are local"
    )]
    async fn run(&self, state: &S, arguments: Value) -> Result<S, FunctionError> {
        (self.callback)(state, arguments).await
    }
}
