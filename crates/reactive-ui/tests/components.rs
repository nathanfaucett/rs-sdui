use futures::executor::block_on;
use futures::future::ready;
use reactive_ui::{
    ComponentInstance, ComponentMessage, ComponentNode, ReactiveBinding, RenderId, Signal,
    component, flush_microtasks,
};
use serde_json::json;

#[component]
async fn Counter() -> Template {
    ready(()).await;
    ComponentNode::new("Text").with_props(json!({"value": 1}))
}

#[derive(Clone)]
struct RepeatProps<T> {
    value: T,
}

#[component]
async fn Repeat<T>(props: RepeatProps<T>) -> Template
where
    T: Clone + Send + Sync + serde::Serialize + 'static,
{
    ComponentNode::new("Text").with_props(json!({"value": props.value}))
}

#[derive(Clone)]
struct SignalProps {
    count: Signal<i32>,
}

#[component]
async fn BoundCounter(props: SignalProps) -> Template {
    let count = props.count;
    let label = count.read_only().map(|value| format!("Count: {value}"));
    ComponentNode::new("Text")
        .with_binding(ReactiveBinding::new("count", count))
        .with_binding(ReactiveBinding::new("label", label))
}

#[test]
fn component_factory_awaits_async_mount() {
    let component = block_on(ComponentInstance::mount(Counter(), ()));

    assert_eq!(component.assignment().render_id, RenderId::new(1));
}

#[test]
fn component_supports_generic_props() {
    let component = block_on(ComponentInstance::mount(
        RepeatBuilder::<i32>::new(),
        RepeatProps { value: 3 },
    ));

    assert_eq!(component.assignment().all_ids(), vec![RenderId::new(1)]);
}

#[test]
fn component_updates_only_changed_signal_bindings() {
    let count = Signal::new(1);
    let mut component = block_on(ComponentInstance::mount(
        BoundCounterBuilder::new(),
        SignalProps {
            count: count.clone(),
        },
    ));
    count.set(2);
    flush_microtasks();

    let messages = component.update(&component.state().clone());

    assert_eq!(
        messages,
        vec![
            ComponentMessage::UpdateData {
                path: "/count".to_string(),
                value: json!(2),
            },
            ComponentMessage::UpdateData {
                path: "/label".to_string(),
                value: json!("Count: 2"),
            },
        ]
    );
}

#[test]
fn component_mount_produces_the_function_tree() {
    let renderer = reactive_ui::NoopRenderer::<reactive_ui::ErasedReactive>::new();
    let (local, _remote) = reactive_ui::InMemoryTransport::pair();
    let instance = block_on(reactive_ui::ReactiveInstance::mount(
        Counter(),
        (),
        renderer,
        local,
    ))
    .unwrap();

    assert_eq!(
        instance.initial_output().assignment.render_id,
        RenderId::new(1)
    );
}
