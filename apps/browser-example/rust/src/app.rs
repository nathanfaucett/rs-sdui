//! Mounts the browser shell: renderer, transport, handlers, and resolvers.

use std::sync::Arc;

use reactive_ui::{
    CallFuture, FunctionRegistry, MaybeSend, MaybeSync, NoopTransport, ReactiveInstance,
    RegistryExecutor, Signal,
};
use reactive_ui_a2ui::A2uiRenderer;
use sdui_todo::COMMAND_CATALOG_ID as TODO_COMMAND_CATALOG_ID;
use sdui_todo::TodoApp;
use sdui_todo::view::{
    AddTodoFunction, ClearCompletedFunction, DeleteTodoFunction, RenameTodoFunction,
    SetFilterFunction, TodoContext, ToggleTodoFunction,
};
use serde_json::Value;

use crate::browser::{
    AddInstanceFunction, BrowserContext, BrowserShellBuilder, BrowserShellProps,
    RemoveInstanceFunction, SetBackendFunction, SetConnectionStatusFunction, SetOnlineFunction,
};
use crate::state::BrowserApp;
use sdui_todo::basic::v1;

/// The mounted browser shell.
pub type ShellInstance = ReactiveInstance<BrowserShellBuilder, A2uiRenderer, NoopTransport>;

/// Mounts the browser shell for one surface.
///
/// The transport has no peer, so the returned instance is the whole loop:
/// callers send messages in, and the instance answers them.
///
/// # Errors
///
/// Returns an error when the renderer cannot create the initial surface.
pub async fn mount(
    surface_id: &str,
) -> Result<(ShellInstance, Signal<BrowserApp>, Signal<TodoApp>), reactive_ui::InstanceError> {
    let app = Signal::new(BrowserApp::default());
    let inline = Signal::new(TodoApp::default());
    let mut instance = ReactiveInstance::mount(
        BrowserShellBuilder::new(),
        BrowserShellProps {
            app: app.clone(),
            inline: inline.clone(),
        },
        // The shell surface mounts mostly basic components, so the basic
        // catalog is its default. The application and host components name
        // their own catalog.
        A2uiRenderer::new(surface_id, v1::CATALOG_ID).with_catalogs(catalog_documents()),
        NoopTransport,
    )
    .await?;
    instance.with_functions(Arc::new(executor(surface_id, app.clone(), inline.clone())));
    Ok((instance, app, inline))
}

/// Standard catalog documents served to connecting renderers.
///
/// The Todo commands and the basic package come from the Todo application, so
/// the shell cannot drift from the mounted handlers. The application and host
/// packages come from the same files the builders are generated from. Command
/// declarations come from the shell registry, so they cannot drift either.
///
/// # Panics
///
/// Panics when a packaged catalog is not valid JSON, which cannot happen because
/// the builders are generated from the same file.
#[must_use]
pub fn catalog_documents() -> Vec<Value> {
    let mut documents = sdui_todo::catalog_documents();
    documents.push(document(include_str!(
        "../../../../packages/a2ui-svelte-application/catalog.json"
    )));
    documents.push(document(include_str!(
        "../../../../packages/a2ui-svelte-application-host/catalog.json"
    )));
    documents.extend(shell_registry().catalog_documents());
    documents
}

/// One packaged catalog document.
fn document(json: &str) -> Value {
    serde_json::from_str(json).expect("a packaged catalog is valid JSON")
}

/// The shell command registry. Handlers are collected per mount; no global
/// registration is involved.
fn shell_registry() -> FunctionRegistry<BrowserContext> {
    let mut registry = FunctionRegistry::default();
    registry.register(AddInstanceFunction::new());
    registry.register(RemoveInstanceFunction::new());
    registry.register(SetBackendFunction::new());
    registry.register(SetOnlineFunction::new());
    registry.register(SetConnectionStatusFunction::new());
    registry
}

/// The inline Todo command registry.
fn inline_registry() -> FunctionRegistry<TodoContext> {
    let mut registry = FunctionRegistry::default();
    registry.register(AddTodoFunction::new());
    registry.register(RenameTodoFunction::new());
    registry.register(ToggleTodoFunction::new());
    registry.register(DeleteTodoFunction::new());
    registry.register(SetFilterFunction::new());
    registry.register(ClearCompletedFunction::new());
    registry
}

/// Runs shell commands and inline Todo commands on one surface.
///
/// One surface mounts two applications, so one executor owns both registries
/// and routes a call by its catalog.
pub struct ShellExecutor {
    shell: RegistryExecutor<BrowserContext>,
    inline: RegistryExecutor<TodoContext>,
}

impl ShellExecutor {
    /// Create an executor for one surface.
    pub fn new(surface_id: &str, app: Signal<BrowserApp>, inline: Signal<TodoApp>) -> Self {
        let shell = RegistryExecutor::new(
            surface_id,
            shell_registry(),
            BrowserContext { app: app.clone() },
        )
        .with_resolver(shell_resolver(app));
        let inline = RegistryExecutor::new(
            surface_id,
            inline_registry(),
            TodoContext {
                app: inline.clone(),
            },
        )
        .with_resolver(todo_resolver(inline));
        Self { shell, inline }
    }
}

impl reactive_ui::FunctionExecutor for ShellExecutor {
    fn execute(&self, call: &a2ui::FunctionCall) -> CallFuture {
        if call.catalog_id.as_deref() == Some(TODO_COMMAND_CATALOG_ID) {
            self.inline.execute(call)
        } else {
            self.shell.execute(call)
        }
    }
}

/// Resolves one data-model path from the live shell state.
fn shell_resolver(
    app: Signal<BrowserApp>,
) -> impl Fn(&str) -> Option<Value> + MaybeSend + MaybeSync + 'static {
    move |path: &str| app.get().data_model().pointer(path).cloned()
}

/// Resolves one data-model path from the live inline Todo state.
fn todo_resolver(
    inline: Signal<TodoApp>,
) -> impl Fn(&str) -> Option<Value> + MaybeSend + MaybeSync + 'static {
    move |path: &str| inline.get().data_model().pointer(path).cloned()
}

/// The executor of one mounted shell surface.
fn executor(surface_id: &str, app: Signal<BrowserApp>, inline: Signal<TodoApp>) -> ShellExecutor {
    ShellExecutor::new(surface_id, app, inline)
}
