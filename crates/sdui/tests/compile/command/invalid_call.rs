use serde::Deserialize;
use sdui::{CatalogDefinition, Command};

const CATALOG: CatalogDefinition = CatalogDefinition::new("test:commands", "Test");

#[derive(Default, serde::Serialize)]
struct State {
    count: i64,
}

#[derive(Command, Deserialize)]
#[command(catalog = CATALOG)]
struct Increment {
    amount: i64,
}

fn main() {
    let handler = Increment::handler(|state: &State, args: Increment| State {
        count: state.count + args.amount,
    });
    let _ = handler.call("one");
    let _ = handler.call();
}
