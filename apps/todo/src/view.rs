use a2ui::{CheckRule, DataBinding, DynamicBoolean, DynamicString};
use sdui::{
    CatalogDefinition, Command, CommandValue, Element, FormatTemplate, Template, ViewScope,
};
use serde::Deserialize;
use serde_json::json;

use crate::state::{Filter, FilterPaths, TodoApp, TodoAppPaths, TodoPaths};

pub const COMMAND_CATALOG_ID: &str = "todo:commands";
const COMMANDS: CatalogDefinition =
    CatalogDefinition::new(COMMAND_CATALOG_ID, "Todo application commands");

/// Adds one Todo with a non-empty title.
#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
pub struct AddTodo {
    title: String,
}

/// Renames one Todo with a non-empty title.
#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
pub struct RenameTodo {
    id: u64,
    title: String,
}

/// Completes or reopens one Todo.
#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
pub struct ToggleTodo {
    id: u64,
}

/// Deletes one Todo.
#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
pub struct DeleteTodo {
    id: u64,
}

#[derive(Clone, Copy, Debug, CommandValue, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SetFilterFilter {
    All,
    Active,
    Completed,
}

/// Selects the visible Todo filter.
#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
pub struct SetFilter {
    filter: SetFilterFilter,
}

/// Deletes every completed Todo.
#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
pub struct ClearCompleted {}
use crate::basic::v1::{
    self, Button, ButtonVariant, Card, Column, List, Row, RowAlign, RowJustify, Text, TextField, TextVariant,
};

impl TodoApp {
    #[must_use]
    pub fn view(scope: ViewScope<Self>) -> Element {
        todo(&scope.paths()).into()
    }
}

fn todo(paths: &TodoAppPaths) -> Column {
    let clear_completed =
        ClearCompleted::handler(|state: &TodoApp, _args: ClearCompleted| state.clear_completed());
    let filter = paths.filter();
    let summary = paths.summary();
    Column::new((
        composer(paths.draft()),
        List::new(Template::new(paths.todos(), {
            let filter = filter.clone();
            move |item| todo_card(&item, &filter)
        })),
        empty_message(
            "No tasks yet. Add one above.",
            all([filter.all().into(), negate(summary.has_todos())]),
        ),
        empty_message(
            "No active tasks.",
            all([filter.active().into(), negate(summary.has_active())]),
        ),
        empty_message(
            "No completed tasks.",
            all([filter.completed().into(), negate(summary.has_completed())]),
        ),
        Text::new(v1::functions::format_string(
            FormatTemplate::new(
                "${remaining} ${pluralize(value:${remaining},one:'task remaining',other:'tasks remaining')}",
            )
            .path("remaining", summary.remaining()),
        ))
        .variant(TextVariant::Caption),
        filters(&filter),
        Button::new(
            Text::new(v1::functions::format_string(
                FormatTemplate::new("Clear completed (${completed})")
                    .path("completed", summary.completed()),
            )),
            clear_completed.call(),
        )
        .variant(ButtonVariant::Borderless),
    ))
}

fn composer(draft: DataBinding) -> Row {
    let add_todo = AddTodo::handler(|state: &TodoApp, args: AddTodo| state.add_title(&args.title));
    let title_rule = non_empty_title(draft.clone());
    Row::new((
        Column::new((
            TextField::new("New task", draft.clone())
                .placeholder("What needs to be done?")
                .checks([non_blank_title_if_present(draft.clone())]),
            hidden(
                Text::new("Enter a non-whitespace title").variant(TextVariant::Caption),
                DynamicBoolean::from(v1::functions::or(json!([
                    DynamicBoolean::from(v1::functions::not(v1::functions::required(draft.clone()))),
                    DynamicBoolean::from(v1::functions::regex("\\S", draft.clone()))
                ]))),
            ),
        ))
        .weight(serde_json::json!(1)),
        Button::new(Text::new("+"), add_todo.call(draft))
            .variant(ButtonVariant::Primary)
            .checks([title_rule]),
    ))
    .align(RowAlign::End)
    .justify(RowJustify::Start)
}

fn empty_message(message: &'static str, visible: DynamicBoolean) -> Element {
    hidden(
        Text::new(message).variant(TextVariant::Caption),
        negate(visible),
    )
}

fn filters(filter: &FilterPaths<TodoApp>) -> Row {
    let set_filter = SetFilter::handler(|state: &TodoApp, args: SetFilter| {
        state.with_filter(match args.filter {
            SetFilterFilter::All => Filter::all(),
            SetFilterFilter::Active => Filter::active(),
            SetFilterFilter::Completed => Filter::completed(),
        })
    });
    let buttons = [
        filter_button(&set_filter, SetFilterFilter::All, "All", filter.all()),
        filter_button(
            &set_filter,
            SetFilterFilter::Active,
            "Active",
            filter.active(),
        ),
        filter_button(
            &set_filter,
            SetFilterFilter::Completed,
            "Completed",
            filter.completed(),
        ),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    Row::new(buttons)
}

fn filter_button(
    set_filter: &SetFilterHandler<TodoApp>,
    filter: SetFilterFilter,
    label: &'static str,
    selected: DataBinding,
) -> [Element; 2] {
    let primary =
        Button::new(Text::new(label), set_filter.call(filter)).variant(ButtonVariant::Primary);
    let default =
        Button::new(Text::new(label), set_filter.call(filter)).variant(ButtonVariant::Default);
    [
        hidden(primary, negate(selected.clone())),
        hidden(default, selected),
    ]
}

fn todo_card(item: &TodoPaths, filter: &FilterPaths<TodoApp>) -> Element {
    let rename_todo =
        RenameTodo::handler(|state: &TodoApp, args: RenameTodo| state.rename(args.id, &args.title));
    let toggle_todo =
        ToggleTodo::handler(|state: &TodoApp, args: ToggleTodo| state.toggle(args.id));
    let delete_todo =
        DeleteTodo::handler(|state: &TodoApp, args: DeleteTodo| state.remove(args.id));
    let id = item.id();
    let title = item.title();
    let completed = item.completed();
    let title_rule = non_empty_title(title.clone());
    let visible = any([
        filter.all().into(),
        all([filter.active().into(), negate(completed.clone())]),
        all([filter.completed().into(), completed.clone().into()]),
    ]);

    hidden(
        Card::new(Column::new((
            hidden(
                Text::new("Active").variant(TextVariant::Caption),
                completed.clone(),
            ),
            hidden(
                Text::new("Completed").variant(TextVariant::Caption),
                negate(completed.clone()),
            ),
            TextField::new(
                v1::functions::format_string(
                    FormatTemplate::new("Edit ${title}").path("title", title.clone()),
                ),
                title.clone(),
            )
                .checks([non_blank_title_if_present(title.clone())]),
            Row::new((
                Element::from(
                    Button::new(
                        Text::new("Save"),
                        rename_todo.call(id.clone(), title.clone()),
                    )
                    .checks([title_rule]),
                )
                .property(
                    "@accessibility",
                    json!({"label": DynamicString::from(v1::functions::format_string(FormatTemplate::new("Save ${title}").path("title", title.clone())))}),
                ),
                labeled_hidden(
                    Button::new(
                        Text::new("Complete"),
                        toggle_todo.call(id.clone()),
                    ),
                    v1::functions::format_string(
                        FormatTemplate::new("Complete ${title}").path("title", title.clone()),
                    ),
                    completed.clone(),
                ),
                labeled_hidden(
                    Button::new(
                        Text::new("Reopen"),
                        toggle_todo.call(id.clone()),
                    ),
                    v1::functions::format_string(
                        FormatTemplate::new("Reopen ${title}").path("title", title.clone()),
                    ),
                    negate(completed),
                ),
                Element::from(
                    Button::new(
                        Text::new("Delete"),
                        delete_todo.call(id),
                    )
                    .variant(ButtonVariant::Default),
                )
                .property(
                    "@accessibility",
                    json!({"label": DynamicString::from(v1::functions::format_string(FormatTemplate::new("Delete ${title}").path("title", title)))}),
                ),
            )),
        ))),
        negate(visible),
    )
}

fn hidden(view: impl Into<Element>, condition: impl Into<DynamicBoolean>) -> Element {
    let condition = condition.into();
    view.into()
        .property("@accessibility", json!({"hidden": condition}))
}

fn labeled_hidden(
    view: impl Into<Element>,
    label: impl Into<DynamicString>,
    condition: impl Into<DynamicBoolean>,
) -> Element {
    let label = label.into();
    let condition = condition.into();
    view.into().property(
        "@accessibility",
        json!({"label": label, "hidden": condition}),
    )
}

fn all(values: impl IntoIterator<Item = DynamicBoolean>) -> DynamicBoolean {
    v1::functions::and(json!(values.into_iter().collect::<Vec<_>>())).into()
}

fn any(values: impl IntoIterator<Item = DynamicBoolean>) -> DynamicBoolean {
    v1::functions::or(json!(values.into_iter().collect::<Vec<_>>())).into()
}

fn negate(value: impl Into<DynamicBoolean>) -> DynamicBoolean {
    v1::functions::not(value).into()
}

fn non_empty_title(path: impl Into<DynamicString>) -> CheckRule {
    CheckRule::new(v1::functions::regex("\\S", path)).message("Enter a non-whitespace title")
}

fn non_blank_title_if_present(path: DataBinding) -> CheckRule {
    CheckRule::new(v1::functions::or(json!([
        DynamicBoolean::from(v1::functions::not(v1::functions::required(path.clone(),))),
        DynamicBoolean::from(v1::functions::regex("\\S", path))
    ])))
    .message("Enter a non-whitespace title")
}
