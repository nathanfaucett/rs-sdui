use std::{
    any::{TypeId, type_name},
    collections::{BTreeMap, HashMap},
    fmt,
    marker::PhantomData,
    sync::Arc,
};

use a2ui::{CallAgentFunctionMessage, FunctionError};

use serde_json::Value;

use crate::{
    ApplicationError, CommandRegistration, MaybeSend, MaybeSync,
    function::{Catalog, CatalogSet, error},
    view::command::{ErasedCallback, ErasedRollback},
};

pub struct CollectedCommands {
    pub catalogs: Vec<Value>,
    registrations: Vec<CommandRegistration>,
}

impl CollectedCommands {
    pub fn collect<S: 'static>(
        input: impl IntoIterator<Item = CommandRegistration>,
    ) -> Result<Self, ApplicationError> {
        let mut registrations = BTreeMap::new();
        for registration in input {
            if registration.state_type() != TypeId::of::<S>() {
                return Err(ApplicationError::InvalidView(format!(
                    "Command '{}:{}' handles state type '{}' instead of '{}'",
                    registration.catalog_id(),
                    registration.name(),
                    registration.state_name(),
                    type_name::<S>()
                )));
            }
            let key = (
                registration.catalog_id().to_owned(),
                registration.name().to_owned(),
            );
            if let Some(existing) = registrations.get(&key) {
                let existing: &CommandRegistration = existing;
                if existing.identity() != registration.identity() {
                    return Err(ApplicationError::InvalidView(format!(
                        "Command '{}:{}' has different handler registrations",
                        key.0, key.1
                    )));
                }
            } else {
                registrations.insert(key, registration);
            }
        }

        let registrations: Vec<_> = registrations.into_values().collect();
        let mut catalogs = BTreeMap::new();
        for registration in &registrations {
            let entry = catalogs
                .entry(registration.catalog_id().to_owned())
                .or_insert_with(|| (registration.catalog_title().to_owned(), Vec::new()));
            if entry.0 != registration.catalog_title() {
                return Err(ApplicationError::InvalidView(format!(
                    "Catalog '{}' has incompatible metadata",
                    registration.catalog_id()
                )));
            }
            let functions: &mut Vec<&CommandRegistration> = &mut entry.1;
            functions.push(registration);
        }
        let catalogs = catalogs
            .into_iter()
            .map(|(id, (title, functions))| catalog_json(&id, &title, &functions))
            .collect();
        Ok(Self {
            catalogs,
            registrations,
        })
    }

    pub fn into_registry<S>(self) -> Result<Option<CommandRegistry<S>>, ApplicationError>
    where
        S: MaybeSend + MaybeSync + 'static,
    {
        if self.registrations.is_empty() {
            return Ok(None);
        }
        let catalogs = CatalogSet::new(
            self.catalogs
                .into_iter()
                .map(Catalog::from_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| ApplicationError::InvalidView(error.to_string()))?,
        )
        .map_err(|error| ApplicationError::InvalidView(error.to_string()))?;
        let mut registry = CommandRegistry::new(catalogs);
        for registration in &self.registrations {
            registry.register_erased(registration);
        }
        Ok(Some(registry))
    }
}

fn catalog_json(id: &str, title: &str, registrations: &[&CommandRegistration]) -> Value {
    let functions: serde_json::Map<_, _> = registrations
        .iter()
        .map(|registration| {
            (
                registration.name().to_owned(),
                registration.function_schema(),
            )
        })
        .collect();
    let any_function = registrations
        .iter()
        .map(|registration| {
            serde_json::json!({"$ref": format!("#/functions/{}", registration.name())})
        })
        .collect::<Vec<_>>();
    serde_json::json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": id,
        "protocolVersion": "1.0",
        "title": title,
        "catalogId": id,
        "components": {},
        "functions": functions,
        "$defs": {"anyFunction": {"oneOf": any_function}}
    })
}

pub struct CommandRegistry<S> {
    catalogs: CatalogSet,
    handlers: HashMap<(String, String), ErasedCallback>,
    marker: PhantomData<fn(&mut S)>,
}

impl<S: 'static> CommandRegistry<S> {
    pub fn new(catalogs: CatalogSet) -> Self {
        Self {
            catalogs,
            handlers: HashMap::new(),
            marker: PhantomData,
        }
    }

    #[allow(
        clippy::future_not_send,
        reason = "native handlers are Send when S is Send; WASM handlers are local"
    )]
    pub async fn execute(
        &self,
        message: &CallAgentFunctionMessage,
        state: &mut S,
    ) -> Result<CommandRollback<S>, FunctionError> {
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
        let rollback = handler(state, Value::Object(function_call.args.clone())).await?;
        Ok(CommandRollback {
            rollback,
            marker: PhantomData,
        })
    }

    fn register_erased(&mut self, registration: &CommandRegistration) {
        self.handlers.insert(
            (
                registration.catalog_id().to_owned(),
                registration.name().to_owned(),
            ),
            Arc::clone(&registration.callback),
        );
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

pub struct CommandRollback<S> {
    rollback: ErasedRollback,
    marker: PhantomData<fn(&mut S)>,
}

impl<S: 'static> CommandRollback<S> {
    pub fn rollback(self, state: &mut S) {
        (self.rollback)(state);
    }
}
