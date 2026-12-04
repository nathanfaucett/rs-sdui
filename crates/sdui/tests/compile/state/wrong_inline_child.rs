use sdui::{A2uiData, Application, Element, ViewScope};
use serde::Serialize;

#[derive(A2uiData, Serialize)]
struct Child {
    count: i64,
}

#[derive(A2uiData, Serialize)]
struct Other {
    name: String,
}

#[derive(A2uiData, Serialize)]
struct Parent {
    other: Other,
}

fn view(scope: ViewScope<Parent>) -> Element {
    Application::new("test:catalog", Child { count: 0 }, |_| {
        Element::new(a2ui::Component::new("", "Text"))
    })
    .inline(scope.paths().other())
}

fn main() {}
