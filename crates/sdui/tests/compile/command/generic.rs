use serde::Deserialize;
use sdui::{CatalogDefinition, Command};

const CATALOG: CatalogDefinition = CatalogDefinition::new("test:commands", "Test");

#[derive(Command, Deserialize)]
#[command(catalog = CATALOG)]
struct Generic<T> {
    value: T,
}

fn main() {}
