use a2ui::{AgentToRendererMessage, RendererToAgentMessage};
use reactive_ui::test_utils::assert_create_surface;
use reactive_ui::{
    ComponentBuilder, ComponentMessage, ComponentNode, ComponentNodeData, ErasedReactive,
    FunctionCall, FunctionResult, IdAssignment, InMemoryTransport, ReactiveBinding,
    ReactiveInstance, RenderId, RenderInput, Renderer, Signal,
};
use reactive_ui_a2ui::{A2uiMessage, A2uiRenderer};
use serde_json::{Value, json};

#[derive(Clone, Debug)]
struct TestBuilder {
    count: Signal<i32>,
}

impl ComponentBuilder for TestBuilder {
    type Props = ();
    type State = i32;

    fn create_state(&self, _props: &Self::Props) -> Self::State {
        self.count.get()
    }

    fn build(&self, _props: &Self::Props, _state: &Self::State) -> ComponentNode {
        ComponentNode::new("Column")
            .with_child(
                ComponentNode::new("Text").with_binding(
                    ReactiveBinding::new("count", self.count.clone()).property("text"),
                ),
            )
            .with_child(ComponentNode::new("Button").with_props(json!({"label": "Increment"})))
    }

    fn update(
        &self,
        _props: &Self::Props,
        state: &mut Self::State,
        _assignment: &IdAssignment,
    ) -> Vec<ComponentMessage> {
        vec![ComponentMessage::UpdateData {
            path: "/count".to_string(),
            value: json!(state),
        }]
    }
}

type TestInstance = ReactiveInstance<TestBuilder, A2uiRenderer, InMemoryTransport>;

fn mounted() -> (TestInstance, A2uiRenderer, Signal<i32>, InMemoryTransport) {
    let count = Signal::new(1);
    let renderer = A2uiRenderer::new("counter", "basic");
    let (local, remote) = InMemoryTransport::pair();
    let instance = ReactiveInstance::new(
        TestBuilder {
            count: count.clone(),
        },
        (),
        renderer.clone(),
        local,
    )
    .unwrap();
    (instance, renderer, count, remote)
}

fn create_surface(message: &A2uiMessage) -> &a2ui::CreateSurface {
    let A2uiMessage::Agent(AgentToRendererMessage::CreateSurface(message)) = message else {
        panic!("expected createSurface, got {message:?}");
    };
    &message.create_surface
}

#[test]
fn mount_and_snapshot_use_standard_messages_and_stable_ids() {
    let (instance, _renderer, _count, _remote) = mounted();
    let initial = create_surface(&instance.initial_output().messages[0]);
    let components = initial.components.as_ref().unwrap();

    assert_eq!(initial.surface_id, "counter");
    assert_eq!(
        components
            .iter()
            .map(|component| component.id())
            .collect::<Vec<_>>(),
        vec![Some("root"), Some("root_i0"), Some("root_i1"),]
    );
    assert_eq!(
        components[1].0.get("text"),
        Some(&json!({"@path": "/count"}))
    );
    assert_eq!(
        initial.data_model.as_ref().unwrap().0.get("count"),
        Some(&json!(1))
    );

    let snapshot = instance.snapshot().unwrap();
    assert_eq!(snapshot.messages, instance.initial_output().messages);
}

#[test]
fn instance_update_emits_data_model_and_snapshot_uses_live_values() {
    let (mut instance, _renderer, count, _remote) = mounted();
    count.set(2);

    let output = instance.update(&2).unwrap();
    let A2uiMessage::Agent(AgentToRendererMessage::UpdateDataModel(update)) = &output.messages[0]
    else {
        panic!("expected updateDataModel");
    };
    assert_eq!(update.update_data_model.path.as_deref(), Some("/count"));
    assert_eq!(update.update_data_model.value, json!(2));

    let snapshot = instance.snapshot().unwrap();
    let surface = create_surface(&snapshot.messages[0]);
    assert_eq!(
        surface.data_model.as_ref().unwrap().0.get("count"),
        Some(&json!(2))
    );
    assert_eq!(
        surface
            .components
            .as_ref()
            .unwrap()
            .iter()
            .map(|component| component.id())
            .collect::<Vec<_>>(),
        vec![Some("root"), Some("root_i0"), Some("root_i1")]
    );
}

#[test]
fn update_props_emits_the_changed_component() {
    let (instance, renderer, _count, _remote) = mounted();
    let output = renderer
        .render(RenderInput::new(
            vec![ComponentMessage::UpdateProps {
                component_id: RenderId::new(2),
                props: json!({"text": "Changed"}),
            }],
            instance.initial_output().assignment.clone(),
        ))
        .unwrap();

    let A2uiMessage::Agent(AgentToRendererMessage::UpdateComponents(update)) = &output.messages[0]
    else {
        panic!("expected updateComponents");
    };
    assert_eq!(update.update_components.components.len(), 1);
    assert_eq!(update.update_components.components[0].id(), Some("root_i0"));
    assert_eq!(
        update.update_components.components[0].0.get("text"),
        Some(&json!("Changed"))
    );
}

#[test]
fn add_move_replace_and_remove_update_parent_child_lists() {
    let (instance, renderer, _count, _remote) = mounted();
    let added = renderer
        .render(RenderInput::new(
            vec![ComponentMessage::AddChild {
                parent_id: RenderId::new(1),
                child: ComponentNodeData::new("Text").with_props(json!({"text": "New"})),
                index: 0,
            }],
            instance.initial_output().assignment.clone(),
        ))
        .unwrap();
    let A2uiMessage::Agent(AgentToRendererMessage::UpdateComponents(update)) = &added.messages[0]
    else {
        panic!("expected updateComponents");
    };
    let parent = update.update_components.components.last().unwrap();
    assert_eq!(
        parent.0.get("children"),
        Some(&json!(["root_kr4", "root_i0", "root_i1"]))
    );

    let moved = renderer
        .render(RenderInput::new(
            vec![ComponentMessage::MoveChild {
                parent_id: RenderId::new(1),
                from_index: 0,
                to_index: 2,
            }],
            added.assignment.clone(),
        ))
        .unwrap();
    let A2uiMessage::Agent(AgentToRendererMessage::UpdateComponents(update)) = &moved.messages[0]
    else {
        panic!("expected updateComponents");
    };
    assert_eq!(
        update.update_components.components[0].0.get("children"),
        Some(&json!(["root_i0", "root_i1", "root_kr4"]))
    );

    let replaced = renderer
        .render(RenderInput::new(
            vec![ComponentMessage::ReplaceChild {
                parent_id: RenderId::new(1),
                index: 0,
                child: ComponentNodeData::new("Text").with_props(json!({"text": "Replacement"})),
            }],
            moved.assignment.clone(),
        ))
        .unwrap();
    assert_eq!(replaced.assignment.children[0].component_type, "Text");

    let removed = renderer
        .render(RenderInput::new(
            vec![ComponentMessage::RemoveChild {
                parent_id: RenderId::new(1),
                child_index: 0,
            }],
            replaced.assignment,
        ))
        .unwrap();
    let A2uiMessage::Agent(AgentToRendererMessage::UpdateComponents(update)) = &removed.messages[0]
    else {
        panic!("expected updateComponents");
    };
    assert_eq!(
        update.update_components.components[0].0.get("children"),
        Some(&json!(["root_i1", "root_kr4"]))
    );
}

#[test]
fn strict_renderer_rejects_orphaning_updates() {
    let (instance, _renderer, _count, _remote) = mounted();
    let renderer = A2uiRenderer::new("counter", "basic").allow_orphan_components(false);
    let result = renderer.render(RenderInput::new(
        vec![ComponentMessage::RemoveChild {
            parent_id: RenderId::new(1),
            child_index: 0,
        }],
        instance.initial_output().assignment.clone(),
    ));

    let error = result.unwrap_err();
    assert!(error.to_string().contains("allow_orphan_components"));
}

#[test]
fn function_messages_use_standard_correlation() {
    let (instance, renderer, _count, _remote) = mounted();
    let output = renderer
        .render(RenderInput::new(
            vec![
                ComponentMessage::CallFunction {
                    correlation_id: "42".to_string(),
                    call: FunctionCall {
                        name: "saveCount".to_string(),
                        catalog_id: None,
                        args: json!({"value": 2}),
                    },
                },
                ComponentMessage::FunctionResponse {
                    correlation_id: "42".to_string(),
                    result: FunctionResult::success(json!(2)),
                },
            ],
            instance.initial_output().assignment.clone(),
        ))
        .unwrap();

    let A2uiMessage::Renderer(RendererToAgentMessage::CallAgentFunction(call)) =
        &output.messages[0]
    else {
        panic!("expected callAgentFunction");
    };
    assert_eq!(call.call_agent_function.function_call_id(), "42");
    assert_eq!(
        call.call_agent_function
            .call_function()
            .catalog_id
            .as_deref(),
        Some("basic")
    );
    let A2uiMessage::Agent(AgentToRendererMessage::AgentFunctionResponse(response)) =
        &output.messages[1]
    else {
        panic!("expected agentFunctionResponse");
    };
    assert_eq!(response.agent_function_response.function_call_id(), "42");
}

#[test]
fn serialized_mount_works_with_shared_test_assertions() {
    let (instance, _renderer, _count, _remote) = mounted();
    let messages = instance
        .initial_output()
        .messages
        .iter()
        .map(serde_json::to_value)
        .collect::<Result<Vec<Value>, _>>()
        .unwrap();

    assert_create_surface(&messages);
}

#[test]
fn renderer_is_compatible_with_erased_reactive_values() {
    fn assert_renderer<R: Renderer<ErasedReactive, Message = A2uiMessage>>(_renderer: &R) {}
    assert_renderer(&A2uiRenderer::new("counter", "basic"));
}
