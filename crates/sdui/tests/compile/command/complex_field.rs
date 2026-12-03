use sdui::{CatalogDefinition, Command};
use serde::Deserialize;

const CATALOG: CatalogDefinition = CatalogDefinition::new("test:commands", "Test");

#[derive(Command, Deserialize)]
#[command(catalog = CATALOG)]
struct Complex {
    values: Vec<String>,
}

fn main() {}
