//! First vertical slice: a signal-driven counter mounted through the A2UI renderer.

use a2ui::{
    ActionEvent, ActionMessage, AgentToRendererMessage, Event, ProtocolVersion,
    RendererToAgentMessage,
};
use futures::executor::block_on;
use reactive_ui::{InMemoryTransport, ReactiveInstance, RenderOutput, Signal, component};
use reactive_ui_a2ui::{A2uiMessage, A2uiRenderer};
use serde_json::{Value, json};

include!(concat!(env!("OUT_DIR"), "/a2ui_catalogs.rs"));

use basic::{Button, Column, Text, TextVariant};

#[derive(Clone)]
struct CounterProps {
    count: Signal<i32>,
}

#[component]
async fn Counter(props: CounterProps) -> Template {
    let count = props.count;
    Column::new((
        Text::new(
            count
                .read_only()
                .map(|value| format!("count: {value}"))
                .bind(reactive_ui::DataPath::root().segment("count")),
        )
        .variant(TextVariant::Body),
        Button::new(Text::new("+"), Event::new("increment")),
    ))
}

const SURFACE_ID: &str = "counter";

fn mount() -> (
    ReactiveInstance<CounterBuilder, A2uiRenderer, InMemoryTransport>,
    Signal<i32>,
) {
    let count = Signal::new(0);
    let (local, _remote) = InMemoryTransport::pair();
    let mut instance = block_on(ReactiveInstance::mount(
        CounterBuilder::new(),
        CounterProps {
            count: count.clone(),
        },
        A2uiRenderer::new(SURFACE_ID, basic::CATALOG_ID),
        local,
    ))
    .expect("counter must mount");
    instance.on_action("increment", {
        let count = count.clone();
        move |_event| count.update(|value| *value += 1)
    });
    (instance, count)
}

#[test]
fn mount_creates_the_surface_with_deterministic_ids() {
    let (instance, _count) = mount();
    let output = instance.initial_output();

    assert_eq!(output.messages.len(), 1);
    let A2uiMessage::Agent(AgentToRendererMessage::CreateSurface(surface)) = &output.messages[0]
    else {
        panic!("mount must emit one createSurface message");
    };
    assert_eq!(surface.create_surface.surface_id, SURFACE_ID);
    let ids = component_ids(surface);
    // Column, its bound Text, the Button, and the Button's label Text.
    assert_eq!(ids, vec!["root", "root_i0", "root_i1", "root_i1_i0"]);

    let assignment = &output.assignment;
    assert_eq!(assignment.component_type, "Column");
    assert_eq!(assignment.children[0].component_type, "Text");
    assert_eq!(
        assignment.children[0].props.get("text"),
        Some(&json!({"@path": "/count"}))
    );
    let button = &assignment.children[1];
    assert_eq!(button.named.len(), 1);
    assert_eq!(button.named[0].property, "child");
    assert_eq!(button.named[0].assignment.component_type, "Text");
    assert_eq!(
        button.props.get("action"),
        Some(&json!({"event": {"name": "increment"}}))
    );
}

#[test]
fn initial_data_model_mirrors_the_signal() {
    let (instance, _count) = mount();

    assert_eq!(
        data_model(instance.initial_output()),
        json!({"count": "count: 0"})
    );
}

#[test]
fn click_updates_only_the_bound_data_model_path() {
    let (mut instance, count) = mount();
    reactive_ui::flush_microtasks();

    let output = block_on(instance.handle_message(&click())).expect("click must render");

    assert_eq!(count.get(), 1);
    assert_eq!(
        output,
        vec![A2uiMessage::Agent(
            a2ui::UpdateDataModel::new(SURFACE_ID, "/count", json!("count: 1")).into_message()
        )]
    );
}

#[test]
fn snapshot_keeps_the_same_ids_and_current_values() {
    let (mut instance, count) = mount();

    block_on(instance.handle_message(&click())).expect("click must render");
    count.set(3);
    reactive_ui::flush_microtasks();

    let snapshot = instance.snapshot().expect("snapshot must render");
    let A2uiMessage::Agent(AgentToRendererMessage::CreateSurface(surface)) = &snapshot.messages[0]
    else {
        panic!("snapshot must emit one createSurface message");
    };
    assert_eq!(
        component_ids(surface),
        vec!["root", "root_i0", "root_i1", "root_i1_i0"]
    );
    assert_eq!(data_model(&snapshot), json!({"count": "count: 3"}));
}

fn click() -> RendererToAgentMessage {
    RendererToAgentMessage::Action(ActionMessage {
        version: ProtocolVersion::V1_0,
        action: ActionEvent {
            name: "increment".to_owned(),
            user_message: None,
            surface_id: SURFACE_ID.to_owned(),
            source_component_id: "root_i1".to_owned(),
            timestamp: "2026-01-01T00:00:00Z".to_owned(),
            context: serde_json::Map::new(),
            metadata: None,
        },
    })
}

fn component_ids(surface: &a2ui::CreateSurfaceMessage) -> Vec<String> {
    surface
        .create_surface
        .components
        .as_deref()
        .unwrap_or_default()
        .iter()
        .filter_map(|component| component.id().map(str::to_owned))
        .collect()
}

fn data_model(output: &RenderOutput<A2uiMessage>) -> Value {
    let A2uiMessage::Agent(AgentToRendererMessage::CreateSurface(surface)) = &output.messages[0]
    else {
        panic!("expected a createSurface message");
    };
    Value::Object(
        surface
            .create_surface
            .data_model
            .clone()
            .expect("createSurface must carry a data model")
            .0,
    )
}
