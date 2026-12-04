use sdui::{A2uiData, Element, Template, ViewScope};
use serde::Serialize;

#[derive(A2uiData, Serialize)]
struct Item {
    name: String,
}

#[derive(A2uiData, Serialize)]
struct Other {
    name: String,
}

#[derive(A2uiData, Serialize)]
struct State {
    items: Vec<Item>,
}

fn view(scope: ViewScope<State>) -> Element {
    Element::new(a2ui::Component::new("", "List")).children(
        "children",
        Template::new(scope.paths().items(), |item: OtherPaths| {
            Element::new(a2ui::Component::new("", "Text")).property("text", item.name())
        }),
    )
}

fn main() {}
