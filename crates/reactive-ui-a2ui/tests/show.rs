//! Control flow: `Show` swaps branches with a single `UpdateComponents` swap.

use a2ui::AgentToRendererMessage;
use futures::executor::block_on;
use reactive_ui::{InMemoryTransport, ReactiveInstance, RenderOutput, ShowBuilder, Signal, component};
use reactive_ui_a2ui::{A2uiMessage, A2uiRenderer};
use serde_json::{Value, json};

include!(concat!(env!("OUT_DIR"), "/a2ui_catalogs.rs"));

use basic::{Button, Column, Text, TextVariant};

const SURFACE_ID: &str = "show";

fn panel(label: &'static str) -> Column {
    Column::new((
        Text::new(label).variant(TextVariant::Body),
        Button::new(Text::new(label), a2ui::Event::new("noop")),
    ))
}

type ShowInstance = ReactiveInstance<ShowBuilder, A2uiRenderer, InMemoryTransport>;

#[allow(clippy::needless_pass_by_value, reason = "mount keeps one signal owner")]
fn mount(visible: Signal<bool>) -> (ShowInstance, reactive_ui::InMemoryTransport) {
    let show = ShowBuilder::new(visible.read_only())
        .then(panel("then branch"))
        .else_(panel("else branch"));
    let (local, remote) = InMemoryTransport::pair();
    let instance = block_on(ReactiveInstance::mount(
        show.clone(),
        show,
        A2uiRenderer::new(SURFACE_ID, basic::CATALOG_ID),
        local,
    ))
    .expect("show must mount");
    (instance, remote)
}

fn surface_components(output: &RenderOutput<A2uiMessage>) -> Vec<a2ui::Component> {
    match &output.messages[0] {
        A2uiMessage::Agent(AgentToRendererMessage::CreateSurface(surface)) => surface
            .create_surface
            .components
            .clone()
            .unwrap_or_default(),
        _ => panic!("expected a createSurface message"),
    }
}

fn component_ids(components: &[a2ui::Component]) -> Vec<String> {
    components
        .iter()
        .filter_map(|component| component.id().map(str::to_owned))
        .collect()
}

fn data_model(output: &RenderOutput<A2uiMessage>) -> Value {
    match &output.messages[0] {
        A2uiMessage::Agent(AgentToRendererMessage::CreateSurface(surface)) => Value::Object(
            surface
                .create_surface
                .data_model
                .clone()
                .expect("createSurface must carry a data model")
                .0,
        ),
        _ => panic!("expected a createSurface message"),
    }
}

#[test]
fn the_initial_branch_is_the_only_mounted_branch() {
    let visible = Signal::new(true);
    let (instance, _remote) = mount(visible);
    let components = surface_components(instance.initial_output());

    assert_eq!(
        component_ids(&components),
        vec!["root", "root_i0", "root_i1", "root_i1_i0"]
    );
    let text = &components[1];
    assert_eq!(text.0.get("text"), Some(&json!("then branch")));
}

#[test]
fn toggling_swaps_the_branch_in_one_update_components_message() {
    let visible = Signal::new(true);
    let (mut instance, _remote) = mount(visible.clone());

    visible.set(false);
    reactive_ui::flush_microtasks();

    let output = instance
        .update(&instance.state().clone())
        .expect("toggle must render");

    assert_eq!(output.messages.len(), 1);
    let A2uiMessage::Agent(AgentToRendererMessage::UpdateComponents(update)) = &output.messages[0]
    else {
        panic!("toggle must emit one updateComponents message");
    };
    let ids = component_ids(&update.update_components.components);
    assert_eq!(ids.len(), 4);
    // The swapped component keeps its slot, the new children are fresh.
    assert_eq!(ids[0], "root");
    assert!(ids[1].starts_with("root_kr"));
    assert_ne!(ids[1], "root_i0");
}

#[test]
fn the_old_branch_leaves_the_mounted_tree() {
    let visible = Signal::new(true);
    let (mut instance, _remote) = mount(visible.clone());

    visible.set(false);
    reactive_ui::flush_microtasks();
    instance
        .update(&instance.state().clone())
        .expect("toggle must render");
    let snapshot = instance.snapshot().expect("snapshot must render");

    let components = surface_components(&snapshot);
    let ids = component_ids(&components);
    assert_eq!(ids.len(), 4);
    assert_eq!(ids[0], "root");
    let texts = components
        .iter()
        .filter(|component| component.name() == Some("Text"))
        .filter_map(|component| component.0.get("text").cloned())
        .collect::<Vec<_>>();
    assert_eq!(texts, vec![json!("else branch"), json!("else branch")]);
    assert_eq!(data_model(&snapshot), json!({}));
}

#[derive(Clone)]
struct PanelProps {
    visible: Signal<bool>,
}

#[component]
async fn Panel(props: PanelProps) -> Template {
    let visible = props.visible;
    Column::new((
        Text::new("header").variant(TextVariant::Body),
        ShowBuilder::new(visible.read_only())
            .then(panel("then branch"))
            .else_(panel("else branch")),
    ))
}

type PanelInstance = ReactiveInstance<PanelBuilder, A2uiRenderer, InMemoryTransport>;

#[test]
fn a_nested_show_swaps_only_its_own_slot() {
    let visible = Signal::new(true);
    let (local, _remote) = InMemoryTransport::pair();
    let mut instance = block_on(ReactiveInstance::mount(
        PanelBuilder::new(),
        PanelProps {
            visible: visible.clone(),
        },
        A2uiRenderer::new(SURFACE_ID, basic::CATALOG_ID),
        local,
    ))
    .expect("panel must mount");
    let _: fn() -> PanelInstance = || unreachable!();

    let before = component_ids(&surface_components(instance.initial_output()));
    assert_eq!(
        before,
        vec![
            "root",
            "root_i0",
            "root_i1",
            "root_i1_i0",
            "root_i1_i1",
            "root_i1_i1_i0"
        ]
    );

    visible.set(false);
    reactive_ui::flush_microtasks();
    let output = instance
        .update(&instance.state().clone())
        .expect("toggle must render");

    let A2uiMessage::Agent(AgentToRendererMessage::UpdateComponents(update)) = &output.messages[0]
    else {
        panic!("toggle must emit one updateComponents message");
    };
    // The header text keeps its slot; only the show slot is replaced.
    assert_eq!(
        component_ids(&update.update_components.components)[0],
        "root_i1"
    );
    let snapshot = instance.snapshot().expect("snapshot must render");
    let texts = surface_components(&snapshot)
        .iter()
        .filter(|component| component.name() == Some("Text"))
        .filter_map(|component| component.0.get("text").cloned())
        .collect::<Vec<_>>();
    assert_eq!(
        texts,
        vec![json!("header"), json!("else branch"), json!("else branch")]
    );
}
