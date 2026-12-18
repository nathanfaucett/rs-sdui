//! Control flow: `For` diffs a keyed list into minimal add, move, and remove updates.

use a2ui::AgentToRendererMessage;
use futures::executor::block_on;
use reactive_ui::{ForBuilder, InMemoryTransport, Paths, ReactiveInstance, Signal};
use reactive_ui_a2ui::{A2uiMessage, A2uiRenderer};
use serde::{Deserialize, Serialize};
use serde_json::json;

include!(concat!(env!("OUT_DIR"), "/a2ui_catalogs.rs"));

use basic::{Column, Text, TextVariant};

const SURFACE_ID: &str = "list";

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, Paths)]
struct Item {
    id: String,
    label: String,
}

fn row(item: &Item) -> reactive_ui::ComponentNode {
    Column::new((Text::new(item.label.clone()).variant(TextVariant::Body),)).into()
}

/// One row whose label comes from a signal bound to the data model.
fn bound_row(item: &Item) -> reactive_ui::ComponentNode {
    let label = Signal::new(item.label.clone());
    Column::new((
        Text::new(label.read_only().bind(Item::paths().label())).variant(TextVariant::Body),
    ))
    .into()
}

type ForInstance = ReactiveInstance<ForBuilder, A2uiRenderer, InMemoryTransport>;

#[allow(clippy::needless_pass_by_value, reason = "mount keeps one list owner")]
fn mount(items: Signal<Vec<Item>>) -> (ForInstance, InMemoryTransport) {
    let builder = ForBuilder::new(items.read_only(), |item: &Item| item.id.clone(), row);
    let (local, remote) = InMemoryTransport::pair();
    let instance = block_on(ReactiveInstance::mount(
        builder.clone(),
        builder,
        A2uiRenderer::new(SURFACE_ID, basic::CATALOG_ID),
        local,
    ))
    .expect("list must mount");
    (instance, remote)
}

fn surface_components(output: &reactive_ui::RenderOutput<A2uiMessage>) -> Vec<a2ui::Component> {
    match &output.messages[0] {
        A2uiMessage::Agent(AgentToRendererMessage::CreateSurface(surface)) => surface
            .create_surface
            .components
            .clone()
            .unwrap_or_default(),
        _ => panic!("expected a createSurface message"),
    }
}

fn update_messages(instance: &mut ForInstance) -> Vec<a2ui::UpdateComponentsMessage> {
    let output = instance
        .update(&instance.state().clone())
        .expect("list update must render");
    output
        .messages
        .iter()
        .filter_map(|message| match message {
            A2uiMessage::Agent(AgentToRendererMessage::UpdateComponents(update)) => {
                Some(update.clone())
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_initial_list_mounts_one_row_per_item() {
    let items = Signal::new(vec![
        Item {
            id: "a".to_owned(),
            label: "first".to_owned(),
        },
        Item {
            id: "b".to_owned(),
            label: "second".to_owned(),
        },
    ]);
    let (instance, _remote) = mount(items);
    let components = surface_components(instance.initial_output());

    assert_eq!(components.len(), 5);
    let labels = components
        .iter()
        .filter(|component| component.name() == Some("Text"))
        .filter_map(|component| component.0.get("text").cloned())
        .collect::<Vec<_>>();
    assert_eq!(labels, vec![json!("first"), json!("second")]);
}

#[test]
fn removing_an_item_removes_only_that_row() {
    let items = Signal::new(vec![
        Item {
            id: "a".to_owned(),
            label: "first".to_owned(),
        },
        Item {
            id: "b".to_owned(),
            label: "second".to_owned(),
        },
    ]);
    let (mut instance, _remote) = mount(items.clone());

    items.update(|items| items.retain(|item| item.id != "a"));
    reactive_ui::flush_microtasks();

    let updates = update_messages(&mut instance);
    assert_eq!(updates.len(), 1);
    let removed = updates[0]
        .update_components
        .components
        .iter()
        .filter_map(|component| component.id().map(str::to_owned))
        .collect::<Vec<_>>();
    assert_eq!(removed, vec!["root"]);
}

#[test]
fn adding_an_item_adds_only_that_row() {
    let items = Signal::new(vec![Item {
        id: "a".to_owned(),
        label: "first".to_owned(),
    }]);
    let (mut instance, _remote) = mount(items.clone());

    items.update(|items| {
        items.push(Item {
            id: "b".to_owned(),
            label: "second".to_owned(),
        });
    });
    reactive_ui::flush_microtasks();

    let updates = update_messages(&mut instance);
    assert_eq!(updates.len(), 1);
    let added = updates[0]
        .update_components
        .components
        .iter()
        .filter_map(|component| component.id().map(str::to_owned))
        .collect::<Vec<_>>();
    // The new row and its child get fresh keyed IDs; the parent follows last.
    assert_eq!(added, vec!["root_kr4", "root_kr4_kr5", "root"]);
}

#[test]
fn adding_an_item_binds_the_new_row_data_before_its_components() {
    let items = Signal::new(vec![Item {
        id: "a".to_owned(),
        label: "first".to_owned(),
    }]);
    let builder = ForBuilder::new(items.read_only(), |item: &Item| item.id.clone(), bound_row);
    let (local, _remote) = InMemoryTransport::pair();
    let mut instance = block_on(ReactiveInstance::mount(
        builder.clone(),
        builder,
        A2uiRenderer::new(SURFACE_ID, basic::CATALOG_ID),
        local,
    ))
    .expect("bound list must mount");

    items.update(|items| {
        items.push(Item {
            id: "b".to_owned(),
            label: "second".to_owned(),
        });
    });
    reactive_ui::flush_microtasks();

    let output = instance
        .update(&instance.state().clone())
        .expect("bound list update must render");
    let mut data_values = Vec::new();
    let mut components_at = None;
    for (index, message) in output.messages.iter().enumerate() {
        match message {
            A2uiMessage::Agent(AgentToRendererMessage::UpdateDataModel(update)) => {
                data_values.push(update.update_data_model.clone());
            }
            A2uiMessage::Agent(AgentToRendererMessage::UpdateComponents(_)) => {
                components_at = Some(index);
            }
            _ => {}
        }
    }

    for m in &output.messages { eprintln!("MESSAGE: {m:?}"); }
    // The new row reads a `@path` prop, so its value must reach the data model
    // before the component list that mounts it.
    let first_data = data_values.len();
    assert!(first_data > 0, "an added row must seed its data model");
    assert!(
        components_at.is_some_and(|at| data_values.len() <= at),
        "row data must precede the row components: {:?}",
        output
            .messages
            .iter()
            .map(|message| format!("{message:?}").chars().take(40).collect::<String>())
            .collect::<Vec<_>>()
    );
    assert_eq!(data_values[0].path.as_deref(), Some("/label"));
    assert_eq!(data_values[0].value, json!("second"));
}

#[test]
fn moving_items_keeps_their_component_ids() {
    let items = Signal::new(vec![
        Item {
            id: "a".to_owned(),
            label: "first".to_owned(),
        },
        Item {
            id: "b".to_owned(),
            label: "second".to_owned(),
        },
    ]);
    let (mut instance, _remote) = mount(items.clone());

    items.update(|items| items.reverse());
    reactive_ui::flush_microtasks();

    let updates = update_messages(&mut instance);
    assert_eq!(updates.len(), 1);
    let moved = updates[0]
        .update_components
        .components
        .iter()
        .filter_map(|component| component.id().map(str::to_owned))
        .collect::<Vec<_>>();
    assert_eq!(moved, vec!["root"]);
    let snapshot = instance.snapshot().expect("snapshot must render");
    let labels = surface_components(&snapshot)
        .iter()
        .filter(|component| component.name() == Some("Text"))
        .filter_map(|component| component.0.get("text").cloned())
        .collect::<Vec<_>>();
    assert_eq!(labels, vec![json!("second"), json!("first")]);
}
