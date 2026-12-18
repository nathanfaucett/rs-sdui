//! Typed function handlers collected for each mounted application.

use crate::builder::FunctionResult;
use crate::platform::{MaybeSend, MaybeSync};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::pin::Pin;
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

/// Context supplied to one function invocation.
#[derive(Clone, Debug)]
pub struct FunctionContext<C> {
    /// Surface that initiated the call.
    pub surface_id: String,
    /// Standard A2UI function call correlation ID.
    pub call_id: String,
    /// Cancellation owned by the caller.
    pub cancel: CancellationToken,
    /// Application-owned context.
    pub app_ctx: C,
}

impl<C> FunctionContext<C> {
    /// Create a function context with a new cancellation token.
    #[must_use]
    pub fn new(surface_id: impl Into<String>, call_id: impl Into<String>, app_ctx: C) -> Self {
        Self {
            surface_id: surface_id.into(),
            call_id: call_id.into(),
            cancel: CancellationToken::new(),
            app_ctx,
        }
    }

    /// Replace the cancellation token.
    #[must_use]
    pub fn with_cancellation(mut self, cancel: CancellationToken) -> Self {
        self.cancel = cancel;
        self
    }
}

/// Future returned by an erased function handler.
#[cfg(not(target_arch = "wasm32"))]
pub type FunctionFuture = Pin<Box<dyn Future<Output = FunctionResult> + Send>>;
/// Future returned by an erased function handler.
#[cfg(target_arch = "wasm32")]
pub type FunctionFuture = Pin<Box<dyn Future<Output = FunctionResult>>>;

/// A typed function handler erased for storage in a per-mount registry.
pub trait FunctionHandler<C>: MaybeSend + MaybeSync
where
    C: MaybeSend + MaybeSync + 'static,
{
    /// Catalog containing this function.
    fn catalog(&self) -> &'static str;

    /// Camel-case function name used on the wire.
    fn name(&self) -> &'static str;

    /// Declared JSON result shape used in catalog documents.
    ///
    /// One of `void`, `string`, `number`, `boolean`, `array`, or `object`.
    /// The macro infers the shape from the handler's `Ok` type.
    fn return_type(&self) -> &'static str {
        "object"
    }

    /// Deserialize arguments and execute the function.
    fn execute(&self, args: Value, context: FunctionContext<C>) -> FunctionFuture;

    /// Convert this handler into a registry entry.
    fn registration(self) -> FunctionRegistration<C>
    where
        Self: Sized + 'static,
    {
        FunctionRegistration::new(self)
    }
}

/// One registered function handler.
pub struct FunctionRegistration<C>
where
    C: MaybeSend + MaybeSync + 'static,
{
    catalog: &'static str,
    name: &'static str,
    handler: Arc<dyn FunctionHandler<C>>,
}

impl<C> Clone for FunctionRegistration<C>
where
    C: MaybeSend + MaybeSync + 'static,
{
    fn clone(&self) -> Self {
        Self {
            catalog: self.catalog,
            name: self.name,
            handler: Arc::clone(&self.handler),
        }
    }
}

impl<C> fmt::Debug for FunctionRegistration<C>
where
    C: MaybeSend + MaybeSync + 'static,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FunctionRegistration")
            .field("catalog", &self.catalog)
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl<C> FunctionRegistration<C>
where
    C: MaybeSend + MaybeSync + 'static,
{
    /// Erase a typed handler for registry storage.
    #[must_use]
    pub fn new<H>(handler: H) -> Self
    where
        H: FunctionHandler<C> + 'static,
    {
        let catalog = handler.catalog();
        let name = handler.name();
        Self {
            catalog,
            name,
            handler: Arc::new(handler),
        }
    }
}

/// Function handlers collected for one mounted application.
pub struct FunctionRegistry<C>
where
    C: MaybeSend + MaybeSync + 'static,
{
    handlers: HashMap<(&'static str, &'static str), Arc<dyn FunctionHandler<C>>>,
}

impl<C> fmt::Debug for FunctionRegistry<C>
where
    C: MaybeSend + MaybeSync + 'static,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FunctionRegistry")
            .field("functions", &self.handlers.keys().collect::<Vec<_>>())
            .finish()
    }
}

impl<C> Default for FunctionRegistry<C>
where
    C: MaybeSend + MaybeSync + 'static,
{
    fn default() -> Self {
        Self {
            handlers: HashMap::new(),
        }
    }
}

impl<C> FunctionRegistry<C>
where
    C: MaybeSend + MaybeSync + 'static,
{
    /// Collect handlers discovered while mounting a template.
    #[must_use]
    pub fn collect_from_template(
        registrations: impl IntoIterator<Item = FunctionRegistration<C>>,
    ) -> Self {
        let mut registry = Self::default();
        for registration in registrations {
            registry.handlers.insert(
                (registration.catalog, registration.name),
                registration.handler,
            );
        }
        registry
    }

    /// Register one handler in this mount.
    pub fn register<H>(&mut self, handler: H)
    where
        H: FunctionHandler<C> + 'static,
    {
        let registration = handler.registration();
        self.handlers.insert(
            (registration.catalog, registration.name),
            registration.handler,
        );
    }

    /// Schema-only catalog documents declaring every registered function.
    ///
    /// Documents are grouped by catalog ID in deterministic order. Argument
    /// objects stay open: the Rust handler validates its typed input, and a
    /// declaration never carries the argument types a renderer would need to
    /// close the object again.
    #[must_use]
    pub fn catalog_documents(&self) -> Vec<Value> {
        let mut catalogs = BTreeMap::<&str, serde_json::Map<String, Value>>::new();
        for ((catalog, name), handler) in &self.handlers {
            catalogs.entry(catalog).or_default().insert(
                (*name).to_owned(),
                serde_json::json!({
                    "type": "object",
                    "returnType": handler.return_type(),
                    "properties": {
                        "@call": {"const": name},
                        "args": {"type": "object", "additionalProperties": true},
                    },
                    "required": ["@call", "args"],
                }),
            );
        }
        catalogs
            .into_iter()
            .map(|(catalog, functions)| {
                // Standard catalogs resolve FunctionCall against
                // `$defs/anyFunction`, so every declaration is referenced.
                let any_function = functions
                    .keys()
                    .map(|name| serde_json::json!({"$ref": format!("#/functions/{name}")}))
                    .collect::<Vec<_>>();
                serde_json::json!({
                    "catalogId": catalog,
                    "protocolVersion": "1.0",
                    "functions": functions,
                    "$defs": {"anyFunction": {"oneOf": any_function}},
                })
            })
            .collect()
    }

    /// Execute a registered function with typed arguments and context.
    pub fn execute(
        &self,
        catalog: &str,
        name: &str,
        args: Value,
        context: FunctionContext<C>,
    ) -> FunctionFuture {
        self.handlers.get(&(catalog, name)).map_or_else(
            || {
                let message = format!("unknown function {catalog}/{name}");
                Box::pin(async move { FunctionResult::unknown_function(message) }) as FunctionFuture
            },
            |handler| handler.execute(args, context),
        )
    }
}
