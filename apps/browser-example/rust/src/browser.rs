use a2ui::{Action, CheckRule, DataBinding, DynamicBoolean, DynamicStringList, FunctionCall};
use sdui::{
    A2uiData, ActionResult, Application, CatalogDefinition, Command, Element, FormatTemplate,
    RemoteApplication, Template, ViewScope,
};
use sdui_todo::{TodoApp, basic::v1};
use serde::{Deserialize, Serialize};

use crate::application::app::{Container, ContainerMaxWidth};
use v1::{
    Button, ButtonVariant, Card, Column, Row, RowAlign, RowJustify, Text, TextField,
    TextFieldVariant, TextVariant,
};

const COMMANDS: CatalogDefinition = CatalogDefinition::new("browser:commands", "Browser commands");

const APPLICATION_CATALOG_ID: &str = "https://raw.githubusercontent.com/nathanfaucett/rs-sdui/main/packages/a2ui-svelte-application/catalog.json";

fn set_theme_action(mode: &str) -> Action {
    let mut call = FunctionCall::new("setTheme").catalog_id(APPLICATION_CATALOG_ID);
    call.args.insert("mode".to_owned(), serde_json::json!(mode));
    Action::FunctionCall(call)
}

#[derive(A2uiData, Clone, Debug, Serialize)]
pub struct BrowserInstance {
    pub id: String,
    pub backend: Vec<String>,
    pub session: String,
    pub online: bool,
    pub status: String,
}

impl BrowserInstance {
    fn new(id: u64) -> Self {
        Self {
            id: id.to_string(),
            backend: vec!["worker".to_owned()],
            session: "browser-example".to_owned(),
            online: true,
            status: "offline".to_owned(),
        }
    }
}

#[derive(A2uiData, Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserApp {
    pub instances: Vec<BrowserInstance>,
    pub next_id: u64,
    pub inline_todo: TodoApp,
}

impl Default for BrowserApp {
    fn default() -> Self {
        Self {
            instances: vec![BrowserInstance::new(1), BrowserInstance::new(2)],
            next_id: 3,
            inline_todo: TodoApp::default(),
        }
    }
}

impl BrowserApp {
    /// Declares the complete browser shell in Rust.
    #[must_use]
    pub fn view(scope: ViewScope<Self>) -> Element {
        browser_view(&scope.paths()).into()
    }

    fn add_instance(&self) -> ActionResult<Self> {
        let next_id = self
            .next_id
            .checked_add(1)
            .ok_or("browser instance ID space exhausted")?;
        let mut next = self.clone();
        next.instances.push(BrowserInstance::new(self.next_id));
        next.next_id = next_id;
        Ok(next)
    }

    fn remove_instance(&self, id: &str) -> ActionResult<Self> {
        if !self.instances.iter().any(|instance| instance.id == id) {
            return Err(format!("browser instance {id} no longer exists").into());
        }
        let mut next = self.clone();
        next.instances.retain(|instance| instance.id != id);
        Ok(next)
    }

    fn update_instance(
        &self,
        id: &str,
        update: impl FnOnce(&mut BrowserInstance),
    ) -> ActionResult<Self> {
        let mut next = self.clone();
        let instance = next
            .instances
            .iter_mut()
            .find(|instance| instance.id == id)
            .ok_or_else(|| format!("browser instance {id} no longer exists"))?;
        update(instance);
        Ok(next)
    }

    fn set_connection_status(&self, args: SetConnectionStatus) -> ActionResult<Self> {
        validate_backend(&args.backend)?;
        validate_session(&args.session)?;
        if !matches!(args.status.as_str(), "connected" | "offline" | "error") {
            return Err(format!("unknown connection status {:?}", args.status).into());
        }
        self.update_instance(&args.id, |instance| {
            instance.status = args.status;
            instance.backend = vec![args.backend];
            instance.session = args.session;
            instance.online = args.online;
        })
    }
}

/// Builds the Rust-defined browser application.
#[must_use]
pub fn browser_application() -> Application<BrowserApp> {
    Application::new(v1::CATALOG_ID, BrowserApp::default(), BrowserApp::view)
}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct AddInstance {}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct RemoveInstance {
    id: String,
}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct SetBackend {
    id: String,
    backend: String,
}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct SetOnline {
    id: String,
    online: bool,
}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
struct SetConnectionStatus {
    id: String,
    status: String,
    backend: String,
    session: String,
    online: bool,
}

fn browser_view(paths: &BrowserAppPaths) -> Container {
    let add = AddInstance::handler(|state: &BrowserApp, _args: AddInstance| state.add_instance());
    Container::new(
        Column::new((
            Row::new((
                Column::new((
                    Text::new("Rust + A2UI").variant(TextVariant::Caption),
                    Text::new("A2UI Todo List"),
                    Text::new(
                        "Run the same Rust Todo application inline, in a WASM SharedWorker, or on the Rust WebSocket server. Instances with the same backend and session ID share state; a different ID creates an independent runtime.",
                    )
                    .variant(TextVariant::Caption),
                ))
                .weight(serde_json::json!(1)),
                Row::new((
                    Button::new(Text::new("Light"), set_theme_action("light")).variant(ButtonVariant::Default),
                    Button::new(Text::new("Dark"), set_theme_action("dark")).variant(ButtonVariant::Default),
                    Button::new(Text::new("System"), set_theme_action("system")).variant(ButtonVariant::Default),
                )),
                Button::new(Text::new("Add instance"), add.call()).variant(ButtonVariant::Primary),
            ))
            .justify(RowJustify::SpaceBetween)
            .align(RowAlign::Center),
            Card::new(Column::new((
                Text::new("Inline Todo \u{00b7} native shared-surface composition"),
                sdui_todo::application().inline(paths.inline_todo()),
            ))),
            Row::new(Template::new(paths.instances(), |item| {
                instance_view(&item)
            }))
            .align(RowAlign::Start)
            .justify(RowJustify::Start),
            Text::new("Standard A2UI JSON \u{00b7} shared Rust sessions \u{00b7} renderer-independent transports")
                .variant(TextVariant::Caption),
        )),
    )
    .max_width(ContainerMaxWidth::Xl)
}

fn instance_view(item: &BrowserInstancePaths<BrowserInstance>) -> Element {
    let _backend = SetBackend::handler(|state: &BrowserApp, args: SetBackend| {
        validate_backend(&args.backend)?;
        state.update_instance(&args.id, |instance| instance.backend = vec![args.backend])
    });
    let online = SetOnline::handler(|state: &BrowserApp, args: SetOnline| {
        state.update_instance(&args.id, |instance| instance.online = args.online)
    });
    let status = SetConnectionStatus::handler(|state: &BrowserApp, args: SetConnectionStatus| {
        state.set_connection_status(args)
    });
    let remove = RemoveInstance::handler(|state: &BrowserApp, args: RemoveInstance| {
        state.remove_instance(&args.id)
    });
    let id = item.id();
    let connected = item.online();

    let backend_options = serde_json::json!([
        {"label": "WASM SharedWorker", "value": "worker"},
        {"label": "Rust WebSocket", "value": "websocket"},
    ]);
    let backend_value: DynamicStringList = DataBinding::from(item.backend()).into();

    Card::new(Column::new((
        Row::new((
            Text::new(v1::functions::format_string(
                FormatTemplate::new("Instance ${id}").path("id", id.clone()),
            )),
            Text::new(v1::functions::format_string(
                FormatTemplate::new("Status: ${status}").path("status", item.status()),
            ))
            .variant(TextVariant::Caption),
            Button::new(Text::new("Remove"), remove.call(id.clone())),
        )),
        v1::ChoicePicker::new(backend_options, backend_value)
            .variant(v1::ChoicePickerVariant::MutuallyExclusive)
            .display_style(v1::ChoicePickerDisplayStyle::Chips)
            .label("Backend"),
        TextField::new("Session ID", item.session())
            .variant(TextFieldVariant::ShortText)
            .checks([
                CheckRule::new(v1::functions::required(item.session()))
                    .message("Enter a session ID."),
                CheckRule::new(v1::functions::regex("\\S", item.session()))
                    .message("Enter a session ID."),
            ]),
        hidden(
            Button::new(Text::new("Go offline"), online.call(id.clone(), false)),
            v1::functions::not(connected.clone()),
        ),
        hidden(
            Button::new(Text::new("Go online"), online.call(id.clone(), true)),
            connected,
        ),
        RemoteApplication::new("todo", item.backend().index(0))
            .session(item.session())
            .online(item.online())
            .status_id(id.clone())
            .on_status(status.call(id, "", "", "", false))
            .embed("main"),
    )))
    .into()
}

fn hidden(view: impl Into<Element>, condition: impl Into<DynamicBoolean>) -> Element {
    view.into().property(
        "@accessibility",
        serde_json::json!({"hidden": condition.into()}),
    )
}

fn validate_backend(backend: &str) -> ActionResult<()> {
    if matches!(backend, "worker" | "websocket") {
        Ok(())
    } else {
        Err(format!("unknown browser backend {backend:?}").into())
    }
}

fn validate_session(session: &str) -> ActionResult<()> {
    let session = session.trim();
    if session.is_empty() || session.len() > 128 || session.chars().any(char::is_control) {
        Err("a session ID needs 1-128 printable characters".into())
    } else {
        Ok(())
    }
}
