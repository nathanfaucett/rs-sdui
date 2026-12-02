use a2ui::{CheckRule, DataBinding, DynamicBoolean, DynamicString};
use sdui::{Element, Template};
use serde_json::json;

use crate::basic::todo;
use crate::basic::v1::{
    self, Button, ButtonVariant, Card, Column, List, Row, RowAlign, Text, TextField, TextVariant,
};
use crate::state::TodoApp;

impl TodoApp {
    #[must_use]
    pub fn view() -> Element {
        todo().into()
    }
}

fn todo() -> Column {
    let paths = TodoApp::paths();
    let filter = paths.filter();
    let summary = paths.summary();
    Column::new((
        composer(),
        List::new(Template::new(paths.todos(), todo_card())),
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
            "${/summary/remaining} ${pluralize(value:${/summary/remaining},one:'task remaining',other:'tasks remaining')}",
        ))
        .variant(TextVariant::Caption),
        filters(),
        Button::new(
            Text::new(v1::functions::format_string(
                "Clear completed (${/summary/completed})",
            )),
            todo::functions::clear_completed(),
        )
        .variant(ButtonVariant::Borderless),
    ))
}

fn composer() -> Row {
    let draft = TodoApp::paths().draft();
    let title_rule = non_empty_title(draft.clone());
    Row::new((
        TextField::new("New task", draft.clone())
            .placeholder("What needs to be done?")
            .checks([non_blank_title_if_present(draft.clone())]),
        Button::new(Text::new("+"), todo::functions::add_todo(draft))
            .variant(ButtonVariant::Primary)
            .checks([title_rule]),
    ))
    .align(RowAlign::Start)
}

fn empty_message(message: &'static str, visible: DynamicBoolean) -> Element {
    hidden(
        Text::new(message).variant(TextVariant::Caption),
        negate(visible),
    )
}

fn filters() -> Row {
    let filter = TodoApp::paths().filter();
    let buttons = [
        filter_button(todo::functions::SetFilterFilter::All, "All", filter.all()),
        filter_button(
            todo::functions::SetFilterFilter::Active,
            "Active",
            filter.active(),
        ),
        filter_button(
            todo::functions::SetFilterFilter::Completed,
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
    filter: todo::functions::SetFilterFilter,
    label: &'static str,
    selected: DataBinding,
) -> [Element; 2] {
    let primary = Button::new(Text::new(label), todo::functions::set_filter(filter))
        .variant(ButtonVariant::Primary);
    let default = Button::new(Text::new(label), todo::functions::set_filter(filter))
        .variant(ButtonVariant::Default);
    [
        hidden(primary, negate(selected.clone())),
        hidden(default, selected),
    ]
}

fn todo_card() -> Element {
    let id = DataBinding::new("id");
    let title = DataBinding::new("title");
    let completed = DataBinding::new("completed");
    let title_rule = non_empty_title(title.clone());
    let filter = TodoApp::paths().filter();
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
            TextField::new(v1::functions::format_string("Edit ${title}"), title.clone())
                .checks([non_blank_title_if_present(title.clone())]),
            Row::new((
                Element::from(
                    Button::new(
                        Text::new("Save"),
                        todo::functions::rename_todo(id.clone(), title),
                    )
                    .checks([title_rule]),
                )
                .property(
                    "@accessibility",
                    json!({"label": DynamicString::from(v1::functions::format_string("Save ${title}"))}),
                ),
                labeled_hidden(
                    Button::new(
                        Text::new("Complete"),
                        todo::functions::toggle_todo(id.clone()),
                    ),
                    v1::functions::format_string("Complete ${title}"),
                    completed.clone(),
                ),
                labeled_hidden(
                    Button::new(
                        Text::new("Reopen"),
                        todo::functions::toggle_todo(id.clone()),
                    ),
                    v1::functions::format_string("Reopen ${title}"),
                    negate(completed),
                ),
                Element::from(
                    Button::new(
                        Text::new("Delete"),
                        todo::functions::delete_todo(id),
                    )
                    .variant(ButtonVariant::Default),
                )
                .property(
                    "@accessibility",
                    json!({"label": DynamicString::from(v1::functions::format_string("Delete ${title}"))}),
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
