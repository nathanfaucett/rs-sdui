use sdui::{A2uiData, Element, ViewScope};
use serde::Serialize;

#[derive(A2uiData, Serialize)]
struct State {
    value: String,
}

fn view(scope: ViewScope<State>) -> Element {
    Element::new(a2ui::Component::new("", "Text")).property("text", scope.paths().missing())
}

fn main() {}
