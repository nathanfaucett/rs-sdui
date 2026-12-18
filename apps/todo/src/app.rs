//! Mounts the todo application: renderer, transport, handlers, and resolver.

use std::sync::Arc;

use reactive_ui::{
    FunctionRegistry, MaybeSend, MaybeSync, NoopTransport, ReactiveInstance, RegistryExecutor,
};
use reactive_ui_a2ui::A2uiRenderer;
use serde_json::Value;

use crate::actions::TodoApp;
use crate::basic::v1;
use crate::view::{
    AddTodoFunction, ClearCompletedFunction, DeleteTodoFunction, RenameTodoFunction,
    SetFilterFunction, TodoAppBuilder, TodoContext, TodoProps, ToggleTodoFunction,
};

/// The mounted todo application.
pub type TodoInstance = ReactiveInstance<TodoAppBuilder, A2uiRenderer, NoopTransport>;

/// The application state signal that every handler writes.
pub type TodoSignal = reactive_ui::Signal<TodoApp>;

/// Mounts the todo application for one surface.
///
/// The transport has no peer, so the returned instance is the whole loop:
/// callers send messages in, and the instance answers them.
///
/// # Errors
///
/// Returns an error when the renderer cannot create the initial surface.
pub async fn mount(
    surface_id: &str,
) -> Result<(TodoInstance, TodoSignal), reactive_ui::InstanceError> {
    let app = reactive_ui::Signal::new(TodoApp::default());
    let context = TodoContext { app: app.clone() };
    let transport = NoopTransport;
    let mut instance = ReactiveInstance::mount(
        TodoAppBuilder::new(),
        TodoProps { app: app.clone() },
        A2uiRenderer::new(surface_id, v1::CATALOG_ID).with_catalogs(catalog_documents()),
        transport,
    )
    .await?;
    let executor = RegistryExecutor::new(surface_id, registry(), context)
        .with_resolver(todo_resolver(app.clone()));
    instance.with_functions(Arc::new(executor));
    Ok((instance, app))
}

/// The todo function registry. Handlers are collected per mount; no global
/// registration is involved.
fn registry() -> FunctionRegistry<TodoContext> {
    let mut registry = FunctionRegistry::default();
    registry.register(AddTodoFunction::new());
    registry.register(RenameTodoFunction::new());
    registry.register(ToggleTodoFunction::new());
    registry.register(DeleteTodoFunction::new());
    registry.register(SetFilterFunction::new());
    registry.register(ClearCompletedFunction::new());
    registry
}

/// Standard catalog documents served to connecting renderers.
///
/// The basic catalog comes from the same package file the builders are
/// generated from. Command declarations come from the function registry, so
/// the documents cannot drift from the mounted handlers.
///
/// # Panics
///
/// Panics when the packaged basic catalog is not valid JSON, which cannot
/// happen because the builders are generated from the same file.
#[must_use]
pub fn catalog_documents() -> Vec<Value> {
    let basic = serde_json::from_str(include_str!(
        "../../../packages/a2ui-svelte-basic/catalog.json"
    ))
    .expect("the packaged basic catalog is valid JSON");
    let mut documents = vec![basic];
    documents.extend(registry().catalog_documents());
    documents
}

/// Resolves one data-model path from the live application state.
///
/// Function calls carry `@path` arguments. They resolve against the same
/// projection the view binds against, so no path is matched by hand.
fn todo_resolver(
    app: TodoSignal,
) -> impl Fn(&str) -> Option<Value> + MaybeSend + MaybeSync + 'static {
    move |path: &str| app.get().data_model().pointer(path).cloned()
}
