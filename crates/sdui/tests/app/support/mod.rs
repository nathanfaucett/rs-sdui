use a2ui::{Component, DynamicString};
use sdui::{Action, CatalogDefinition, Command, Element, IntoChildren};
use serde::Deserialize;

pub const CATALOG_ID: &str = "test:catalog";
pub const COMMANDS: CatalogDefinition =
    CatalogDefinition::new(CATALOG_ID, "Test application commands");

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
pub struct Increment {
    pub amount: i64,
}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
pub struct SetCount {
    pub value: i64,
}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
pub struct Mutate {}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
pub struct Load {}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
pub struct FailEffect {}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
pub struct FailTransition {}

#[derive(Command, Deserialize)]
#[command(catalog = COMMANDS)]
pub struct FailSerialization {}

pub fn text(value: impl Into<DynamicString>) -> Element {
    let value: DynamicString = value.into();
    Element::new(Component::new("", "Text")).property("text", value)
}

pub fn button(child: impl Into<Element>, action: impl Into<Action>) -> Element {
    Element::new(Component::new("", "Button"))
        .child("child", child)
        .action("action", action)
}

pub fn column(children: impl IntoChildren) -> Element {
    Element::new(Component::new("", "Column")).children("children", children)
}
