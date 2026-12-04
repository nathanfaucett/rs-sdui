use sdui::{A2uiData, Application, Element, StateSlot, ViewScope};
use serde::Serialize;

#[derive(A2uiData, Serialize)]
struct Child {
    count: i64,
}

#[derive(A2uiData, Serialize)]
struct Parent {
    child: Child,
}

#[derive(A2uiData, Serialize)]
struct Other {
    child: Child,
}

fn child() -> Application<Child> {
    Application::new("test:catalog", Child { count: 0 }, |_| {
        Element::new(a2ui::Component::new("", "Text"))
    })
}

fn view(_scope: ViewScope<Parent>) -> Element {
    let slot: StateSlot<Parent, Child> = Other::paths().child().into();
    child().inline(slot)
}

fn main() {}
