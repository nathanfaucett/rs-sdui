//! The reactive browser shell: state handlers and the shell view.
//!
//! The shell mounts the inline Todo application as a nested child component and
//! one `ApplicationHost` per browser instance. Conditional rendering uses `Show`
//! and keyed lists use `For`, so inactive branches leave the mounted tree.

use std::fmt;

use a2ui::{CheckRule, DataBinding, DataPath, FunctionCall};
use reactive_ui::{
    ComponentNode, Dynamic, ForBuilder, ShowBuilder, Signal, child_template, component, function,
};
use sdui_todo::TodoApp;
use sdui_todo::basic::v1;
use sdui_todo::view::{TodoAppBuilder, TodoProps};
use serde_json::{Value, json};

use crate::application::app::{
    CATALOG_ID as APPLICATION_CATALOG_ID, Container, ContainerMaxWidth, functions as app_functions,
};
use crate::application::host::{ApplicationHost, CATALOG_ID as HOST_CATALOG_ID};
use crate::state::{BrowserApp, BrowserInstance, BrowserInstancePaths, BrowserPaths};

/// Catalog that owns the browser shell commands.
pub const COMMAND_CATALOG_ID: &str = "browser:commands";

/// The canonical surface the host components render into.
pub const REMOTE_SURFACE_ID: &str = "main";

/// The shell surface itself.
pub const SURFACE_ID: &str = "shell";

/// Context that every shell command handler receives.
#[derive(Clone)]
pub struct BrowserContext {
    /// The whole shell state.
    pub app: Signal<BrowserApp>,
}

/// Adds one browser instance.
///
/// # Errors
///
/// Returns an error when the instance ID space is exhausted.
#[function(catalog = "browser:commands")]
pub async fn add_instance(ctx: BrowserContext) -> Result<(), String> {
    let next = ctx.app.get().add_instance()?;
    ctx.app.set(next);
    Ok(())
}

/// Removes one browser instance.
///
/// # Errors
///
/// Returns an error when the instance no longer exists.
#[function(catalog = "browser:commands")]
pub async fn remove_instance(ctx: BrowserContext, id: String) -> Result<(), String> {
    let next = ctx.app.get().remove_instance(&id)?;
    ctx.app.set(next);
    Ok(())
}

/// Selects the transport backend of one instance.
///
/// # Errors
///
/// Returns an error for an unknown instance or backend.
#[function(catalog = "browser:commands")]
pub async fn set_backend(ctx: BrowserContext, id: String, backend: String) -> Result<(), String> {
    validate_backend(&backend)?;
    let next = ctx
        .app
        .get()
        .update_instance(&id, |instance| instance.backend = backend)?;
    ctx.app.set(next);
    Ok(())
}

/// Sets the online flag of one instance.
///
/// # Errors
///
/// Returns an error when the instance no longer exists.
#[function(catalog = "browser:commands")]
pub async fn set_online(ctx: BrowserContext, id: String, online: bool) -> Result<(), String> {
    let next = ctx
        .app
        .get()
        .update_instance(&id, |instance| instance.online = online)?;
    ctx.app.set(next);
    Ok(())
}

/// Applies the status a remote host reports for one instance.
///
/// # Errors
///
/// Returns an error for an unknown instance, backend, session, or status.
#[function(catalog = "browser:commands")]
pub async fn set_connection_status(
    ctx: BrowserContext,
    id: String,
    status: String,
    backend: String,
    session: String,
    online: bool,
) -> Result<(), String> {
    validate_backend(&backend)?;
    if !matches!(status.as_str(), "connected" | "offline" | "error") {
        return Err(format!("unknown connection status {status:?}"));
    }
    let next = ctx.app.get().update_instance(&id, |instance| {
        instance.status = status;
        instance.backend = backend;
        instance.session = session;
        instance.online = online;
    })?;
    ctx.app.set(next);
    Ok(())
}

/// Props of the browser shell.
#[derive(Clone)]
pub struct BrowserShellProps {
    /// The whole shell state.
    pub app: Signal<BrowserApp>,
    /// The inline Todo application state.
    pub inline: Signal<TodoApp>,
}

/// The browser shell.
#[component]
pub async fn BrowserShell(props: BrowserShellProps) -> reactive_ui::Template {
    let app = props.app;
    let inline = props.inline;
    let instances = app.read_only().map(|app| app.instances);

    Container::new(
        v1::Column::new((
            v1::Row::new((
                v1::Column::new((
                    v1::Text::new("Rust + A2UI").variant(v1::TextVariant::Caption),
                    v1::Text::new("A2UI Todo List"),
                    v1::Text::new(
                        "Run the same Rust Todo application inline, in a WASM SharedWorker, or on the Rust WebSocket server. Instances with the same backend and session ID share state; a different ID creates an independent runtime.",
                    )
                    .variant(v1::TextVariant::Caption),
                ))
                .weight(json!(1)),
                v1::Row::new((
                    theme_button("Light", app_functions::SetThemeMode::Light),
                    theme_button("Dark", app_functions::SetThemeMode::Dark),
                    theme_button("System", app_functions::SetThemeMode::System),
                )),
                v1::Button::new(v1::Text::new("Add instance"), shell_call("addInstance"))
                    .variant(v1::ButtonVariant::Primary),
            ))
            .justify(v1::RowJustify::SpaceBetween)
            .align(v1::RowAlign::Center),
            v1::Card::new(v1::Column::new((
                v1::Text::new("Inline Todo · native shared-surface composition"),
                child_template(TodoAppBuilder::new(), TodoProps { app: inline }),
            ))),
            ForBuilder::new(
                instances,
                |instance: &BrowserInstance| instance.id.clone(),
                move |instance: &BrowserInstance| instance_card(&app, instance),
            )
            .container("Row"),
            v1::Text::new(
                "Standard A2UI JSON · shared Rust sessions · renderer-independent transports",
            )
            .variant(v1::TextVariant::Caption),
        )),
    )
    .catalog_id(APPLICATION_CATALOG_ID)
    .max_width(ContainerMaxWidth::Xl)
}

/// One theme button.
fn theme_button(label: &str, mode: app_functions::SetThemeMode) -> v1::Button {
    v1::Button::new(v1::Text::new(label), app_functions::set_theme(mode))
        .variant(v1::ButtonVariant::Default)
}

/// One browser instance card.
fn instance_card(app: &Signal<BrowserApp>, instance: &BrowserInstance) -> ComponentNode {
    let paths = BrowserPaths.instance(&instance.id);
    let id = instance.id.clone();
    let online_id = id.clone();
    let online = app.read_only().map(move |app| is_online(&app, &online_id));
    let offline_id = id.clone();
    let offline = app
        .read_only()
        .map(move |app| !is_online(&app, &offline_id));
    let backend_id = id.clone();
    let backend = app
        .read_only()
        .map(move |app| backend_of(&app, &backend_id));
    let session_id = id.clone();
    let session = app
        .read_only()
        .map(move |app| session_of(&app, &session_id));
    let status_id = id.clone();
    let status = app.read_only().map(move |app| status_of(&app, &status_id));
    let id_value_id = id.clone();
    let id_value = app.read_only().map(move |app| id_of(&app, &id_value_id));

    v1::Card::new(v1::Column::new((
        v1::Row::new((
            v1::Text::new(id.clone()),
            v1::Text::new(Dynamic::signal(paths.status(), status))
                .variant(v1::TextVariant::Caption),
            v1::Button::new(
                v1::Text::new("Remove"),
                shell_call("removeInstance").arg("id", json!(id)),
            ),
        )),
        v1::ChoicePicker::new(backend_options(), Dynamic::signal(paths.backend(), backend))
            .variant(v1::ChoicePickerVariant::MutuallyExclusive)
            .display_style(v1::ChoicePickerDisplayStyle::Chips)
            .label("Backend"),
        v1::TextField::new("Session ID", Dynamic::signal(paths.session(), session))
            .checks([non_blank_session(&paths.session())]),
        ShowBuilder::new(offline).then(v1::Button::new(
            v1::Text::new("Go offline"),
            shell_call("setOnline")
                .arg("id", json!(id))
                .arg("online", json!(false)),
        )),
        ShowBuilder::new(online.clone()).then(v1::Button::new(
            v1::Text::new("Go online"),
            shell_call("setOnline")
                .arg("id", json!(id))
                .arg("online", json!(true)),
        )),
        ApplicationHost::new(REMOTE_SURFACE_ID)
            .application("todo")
            .backend(DataBinding::from(paths.backend()))
            .session(DataBinding::from(paths.session()))
            .online(Dynamic::signal(paths.online(), online))
            .status_id(Dynamic::signal(paths.id(), id_value))
            .status_call(status_call(&paths).into())
            .catalog_id(HOST_CATALOG_ID),
    )))
    .into()
}

/// The backends one instance can select.
fn backend_options() -> Value {
    json!([
        {"label": "WASM SharedWorker", "value": "worker"},
        {"label": "Rust WebSocket", "value": "websocket"},
    ])
}

/// The status call one host sends when its remote status changes.
fn status_call(paths: &BrowserInstancePaths) -> FunctionCall {
    shell_call("setConnectionStatus")
        .arg("id", DataBinding::from(paths.id()))
        .arg("status", json!(""))
        .arg("backend", json!(""))
        .arg("session", json!(""))
        .arg("online", json!(false))
}

/// One catalog function call in the shell catalog.
fn shell_call(name: &str) -> FunctionCall {
    FunctionCall::new(name).catalog_id(COMMAND_CATALOG_ID)
}

/// One check rule that rejects a whitespace-only session ID.
fn non_blank_session(path: &DataPath) -> CheckRule {
    CheckRule::new(v1::functions::regex("\\S", DataBinding::from(path.clone())))
        .message("Enter a session ID.")
}

/// One backend the shell accepts.
fn validate_backend(backend: &str) -> Result<(), String> {
    if matches!(backend, "worker" | "websocket") {
        Ok(())
    } else {
        Err(format!("unknown browser backend {backend:?}"))
    }
}

/// Whether one instance is online.
fn is_online(app: &BrowserApp, id: &str) -> bool {
    instance_field(app, id, |instance| instance.online).unwrap_or(false)
}

/// The transport backend of one instance.
fn backend_of(app: &BrowserApp, id: &str) -> String {
    instance_field(app, id, |instance| instance.backend.clone()).unwrap_or_default()
}

/// The session ID of one instance.
fn session_of(app: &BrowserApp, id: &str) -> String {
    instance_field(app, id, |instance| instance.session.clone()).unwrap_or_default()
}

/// The status of one instance.
fn status_of(app: &BrowserApp, id: &str) -> String {
    instance_field(app, id, |instance| instance.status.clone()).unwrap_or_default()
}

/// The ID of one instance, or an empty ID when it was removed.
fn id_of(app: &BrowserApp, id: &str) -> String {
    app.instances
        .iter()
        .find(|instance| instance.id == id)
        .map_or_else(String::new, |instance| instance.id.clone())
}

/// One field of the instance with this ID.
fn instance_field<T>(
    app: &BrowserApp,
    id: &str,
    field: impl FnOnce(&BrowserInstance) -> T,
) -> Option<T> {
    app.instances
        .iter()
        .find(|instance| instance.id == id)
        .map(field)
}

impl fmt::Debug for BrowserContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BrowserContext").finish_non_exhaustive()
    }
}

impl fmt::Debug for BrowserShellProps {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BrowserShellProps").finish_non_exhaustive()
    }
}
