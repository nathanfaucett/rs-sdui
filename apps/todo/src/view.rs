//! The reactive todo view and its function handlers.

use std::fmt;

use a2ui::{CheckRule, DataBinding, DataPath, FunctionCall};
use reactive_ui::{ComponentNode, ForBuilder, ShowBuilder, Signal, component, function};
use serde_json::json;

use crate::actions::TodoApp;
use crate::basic::v1;
use crate::state::{Filter, Todo};

/// Catalog that owns the todo functions.
pub const COMMAND_CATALOG_ID: &str = "todo:commands";

/// Context that every todo function handler receives.
#[derive(Clone)]
pub struct TodoContext {
    /// The whole application state.
    pub app: Signal<TodoApp>,
}

/// Adds one task from the draft title.
///
/// # Errors
///
/// Returns an error for an empty title or an exhausted ID space.
#[function(catalog = "todo:commands")]
pub async fn add_todo(ctx: TodoContext, title: String) -> Result<(), String> {
    let next = ctx.app.get().add_title(&title)?;
    ctx.app.set(next);
    Ok(())
}

/// Renames one task.
///
/// # Errors
///
/// Returns an error for an empty title or a missing task.
#[function(catalog = "todo:commands")]
pub async fn rename_todo(ctx: TodoContext, id: u64, title: String) -> Result<(), String> {
    let next = ctx.app.get().rename(id, &title)?;
    ctx.app.set(next);
    Ok(())
}

/// Toggles one task.
///
/// # Errors
///
/// Returns an error for a missing task.
#[function(catalog = "todo:commands")]
pub async fn toggle_todo(ctx: TodoContext, id: u64) -> Result<(), String> {
    let next = ctx.app.get().toggle(id)?;
    ctx.app.set(next);
    Ok(())
}

/// Deletes one task.
///
/// # Errors
///
/// Returns an error for a missing task.
#[function(catalog = "todo:commands")]
pub async fn delete_todo(ctx: TodoContext, id: u64) -> Result<(), String> {
    let next = ctx.app.get().remove(id)?;
    ctx.app.set(next);
    Ok(())
}

/// Selects one filter.
///
/// # Errors
///
/// Reserved for validation; selecting a filter always succeeds.
#[function(catalog = "todo:commands")]
pub async fn set_filter(ctx: TodoContext, filter: Filter) -> Result<(), String> {
    let next = ctx.app.get().with_filter(filter);
    ctx.app.set(next);
    Ok(())
}

/// Deletes every complete task.
///
/// # Errors
///
/// Reserved for validation; clearing complete tasks always succeeds.
#[function(catalog = "todo:commands")]
pub async fn clear_completed(ctx: TodoContext) -> Result<(), String> {
    let next = ctx.app.get().clear_completed();
    ctx.app.set(next);
    Ok(())
}

/// Props of the todo view.
#[derive(Clone)]
pub struct TodoProps {
    /// The whole application state.
    pub app: Signal<TodoApp>,
}

/// The todo list.
#[component]
pub async fn TodoApp(props: TodoProps) -> Template {
    let app = props.app;
    let draft = app.read_only().map(|app| app.draft);
    let visible = app.read_only().map(|app| app.visible());
    let has_visible = app.read_only().map(|app| !app.visible().is_empty());
    let no_todos = app.read_only().map(|app| app.todos.is_empty());
    let has_completed = app
        .read_only()
        .map(|app| app.todos.iter().any(|todo| todo.completed));
    let remaining = app.read_only().map(|app| app.summary.remaining_text);

    v1::Column::new((
        composer(&draft),
        ShowBuilder::new(has_visible)
            .then(ForBuilder::new(
                visible,
                |todo: &Todo| todo.id.to_string(),
                {
                    let app = app.clone();
                    move |todo: &Todo| card(&app, todo.id)
                },
            ))
            .else_(v1::Column::new(())),
        ShowBuilder::new(no_todos).then(caption("No tasks yet. Add one above.")),
        caption(remaining.bind(TodoApp::paths().summary().remaining_text())),
        filters(&app),
        ShowBuilder::new(has_completed).then(v1::Button::new(
            v1::Text::new("Clear completed"),
            call("clearCompleted"),
        )),
    ))
}

/// The draft field and the add button.
fn composer(draft: &reactive_ui::Derived<String>) -> v1::Row {
    v1::Row::new((
        v1::Column::new((v1::TextField::new(
            "New task",
            draft.clone().bind(TodoApp::paths().draft()),
        )
        .placeholder("What needs to be done?")
        .checks([non_blank_title(&TodoApp::paths().draft())]),))
        .weight(json!(1)),
        v1::Button::new(
            v1::Text::new("+"),
            FunctionCall::new("addTodo")
                .catalog_id(COMMAND_CATALOG_ID)
                .arg("title", DataBinding::from(TodoApp::paths().draft())),
        )
        .variant(v1::ButtonVariant::Primary)
        .checks([non_blank_title(&TodoApp::paths().draft())]),
    ))
    .align(v1::RowAlign::End)
    .justify(v1::RowJustify::Start)
}

/// The filter buttons.
fn filters(app: &Signal<TodoApp>) -> v1::Row {
    v1::Row::new((
        filter_button(app, Filter::All, "All"),
        filter_button(app, Filter::Active, "Active"),
        filter_button(app, Filter::Completed, "Completed"),
    ))
}

/// One filter button. The selected filter shows the primary variant.
///
/// Returning the builder keeps `Show` an async child template. Converting it
/// to a node here would use the sync build and keep the pending placeholder.
fn filter_button(app: &Signal<TodoApp>, filter: Filter, label: &str) -> ShowBuilder {
    let selected = app.read_only().map(move |app| app.filter == filter);
    let primary = v1::Button::new(v1::Text::new(label), filter_call(filter))
        .variant(v1::ButtonVariant::Primary);
    let plain = v1::Button::new(v1::Text::new(label), filter_call(filter))
        .variant(v1::ButtonVariant::Default);
    ShowBuilder::new(selected).then(primary).else_(plain)
}

/// One task card.
fn card(app: &Signal<TodoApp>, id: u64) -> ComponentNode {
    let title = TodoApp::paths().todos(id).title();
    v1::Card::new(v1::Column::new((
        v1::TextField::new("Title", title_binding(app, id)).checks([non_blank_title(&title)]),
        v1::Row::new((
            v1::Button::new(
                v1::Text::new("Save"),
                FunctionCall::new("renameTodo")
                    .catalog_id(COMMAND_CATALOG_ID)
                    .arg("id", json!(id))
                    .arg("title", DataBinding::from(title.clone())),
            )
            .checks([non_blank_title(&title)]),
            v1::Button::new(
                v1::Text::new("Complete"),
                FunctionCall::new("toggleTodo")
                    .catalog_id(COMMAND_CATALOG_ID)
                    .arg("id", json!(id)),
            ),
            v1::Button::new(
                v1::Text::new("Delete"),
                FunctionCall::new("deleteTodo")
                    .catalog_id(COMMAND_CATALOG_ID)
                    .arg("id", json!(id)),
            )
            .variant(v1::ButtonVariant::Default),
        )),
    )))
    .into()
}

/// Reads one task title from the live state.
fn title_binding(app: &Signal<TodoApp>, id: u64) -> reactive_ui::DynamicString {
    reactive_ui::DynamicString::signal(
        TodoApp::paths().todos(id).title(),
        app.read_only().map(move |app| {
            app.todos
                .iter()
                .find(|todo| todo.id == id)
                .map_or_else(String::new, |todo| todo.title.clone())
        }),
    )
}

/// One caption text node.
fn caption(text: impl Into<reactive_ui::DynamicString>) -> v1::Text {
    v1::Text::new(text).variant(v1::TextVariant::Caption)
}

/// One catalog function call without arguments.
fn call(name: &str) -> FunctionCall {
    FunctionCall::new(name).catalog_id(COMMAND_CATALOG_ID)
}

/// One filter function call.
fn filter_call(filter: Filter) -> FunctionCall {
    FunctionCall::new("setFilter")
        .catalog_id(COMMAND_CATALOG_ID)
        .arg("filter", json!(filter))
}

/// One check rule that rejects a whitespace-only title.
fn non_blank_title(path: &DataPath) -> CheckRule {
    CheckRule::new(v1::functions::regex("\\S", DataBinding::from(path.clone())))
        .message("Enter a non-whitespace title")
}

impl fmt::Debug for TodoContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TodoContext").finish_non_exhaustive()
    }
}

impl fmt::Debug for TodoProps {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TodoProps").finish_non_exhaustive()
    }
}
