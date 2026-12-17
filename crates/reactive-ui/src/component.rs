//! Mounted component state and the reactive test/runtime seam.

use crate::builder::{
    ComponentBuilder, ComponentMessage, ComponentNode, IdAssignment, NamedAssignment, RenderError,
    RenderId, RenderInput, RenderOutput,
};
use crate::renderer::Renderer;
use crate::signal::flush_microtasks;
use crate::signal::{ErasedReactive, Reactive};
use crate::transport::{Transport, TransportControl, TransportError, TransportMessage};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::sync::Arc;

/// Error produced while mounting or updating a reactive instance.
#[derive(Debug, thiserror::Error)]
pub enum InstanceError {
    /// The renderer rejected the component tree or update.
    #[error(transparent)]
    Render(#[from] RenderError),
    /// The transport rejected an update.
    #[error(transparent)]
    Transport(#[from] TransportError),
}

/// State retained by macro-generated components between signal updates.
#[derive(Clone, Debug)]
pub struct ComponentState {
    root: ComponentNode,
    values: BTreeMap<(usize, usize), Value>,
}

impl Default for ComponentState {
    fn default() -> Self {
        Self::new(ComponentNode::new("Empty"))
    }
}

impl ComponentState {
    /// Capture the tree and its initial reactive values.
    #[doc(hidden)]
    #[must_use]
    pub fn new(root: ComponentNode) -> Self {
        let values = binding_values(&root);
        Self { root, values }
    }

    /// Return the tree stored in this state.
    #[doc(hidden)]
    #[must_use]
    pub const fn root(&self) -> &ComponentNode {
        &self.root
    }

    /// Replace the tree after nested child templates resolve, and re-capture values.
    #[doc(hidden)]
    pub fn set_root(&mut self, root: ComponentNode) {
        self.values = binding_values(&root);
        self.root = root;
    }

    /// Emit control-flow updates and data updates for changed bindings.
    #[doc(hidden)]
    pub fn update(&mut self, assignment: &IdAssignment) -> Vec<ComponentMessage> {
        let mut messages = run_updaters(&mut self.root, assignment);
        messages.extend(self.changed_bindings());
        messages
    }

    /// Emit data updates for bindings whose values changed.
    #[doc(hidden)]
    pub fn changed_bindings(&mut self) -> Vec<ComponentMessage> {
        let new_values = binding_values(&self.root);
        let mut changed = BTreeMap::new();
        for (key, value) in &new_values {
            if self.values.get(key) != Some(value)
                && let Some(path) = binding_path(&self.root, *key)
            {
                changed.insert(path, value.clone());
            }
        }
        self.values = new_values;
        changed
            .into_iter()
            .map(|(path, value)| ComponentMessage::UpdateData { path, value })
            .collect()
    }
}

fn run_updaters(node: &mut ComponentNode, assignment: &IdAssignment) -> Vec<ComponentMessage> {
    let mut messages = Vec::new();
    if let Some(updater) = node.updater.clone() {
        messages.extend(updater.update(node, assignment));
    }
    for (child, child_assignment) in node.children.iter_mut().zip(&assignment.children) {
        messages.extend(run_updaters(child, child_assignment));
    }
    for (named, named_assignment) in node.named.iter_mut().zip(&assignment.named) {
        messages.extend(run_updaters(&mut named.node, &named_assignment.assignment));
    }
    messages
}

fn binding_values(root: &ComponentNode) -> BTreeMap<(usize, usize), Value> {
    fn visit(
        node: &ComponentNode,
        node_index: &mut usize,
        values: &mut BTreeMap<(usize, usize), Value>,
    ) {
        let current_node = *node_index;
        *node_index += 1;
        for (binding_index, binding) in node.reactive_bindings.iter().enumerate() {
            values.insert((current_node, binding_index), binding.source.to_value());
        }
        for child in &node.children {
            visit(child, node_index, values);
        }
        for named in &node.named {
            visit(&named.node, node_index, values);
        }
    }

    let mut values = BTreeMap::new();
    visit(root, &mut 0, &mut values);
    values
}

fn binding_path(root: &ComponentNode, target: (usize, usize)) -> Option<String> {
    fn visit(
        node: &ComponentNode,
        node_index: &mut usize,
        target: (usize, usize),
    ) -> Option<String> {
        let current_node = *node_index;
        *node_index += 1;
        if current_node == target.0 {
            let path = &node.reactive_bindings.get(target.1)?.path;
            return Some(if path.starts_with('/') {
                path.clone()
            } else {
                format!("/{path}")
            });
        }
        for child in &node.children {
            if let Some(path) = visit(child, node_index, target) {
                return Some(path);
            }
        }
        for named in &node.named {
            if let Some(path) = visit(&named.node, node_index, target) {
                return Some(path);
            }
        }
        None
    }

    visit(root, &mut 0, target)
}

/// A component tree built once, with its state and deterministic ID assignment.
#[derive(Debug)]
pub struct ComponentInstance<B: ComponentBuilder> {
    builder: B,
    props: B::Props,
    state: B::State,
    root: ComponentNode,
    assignment: IdAssignment,
}

impl<B: ComponentBuilder> ComponentInstance<B> {
    /// Build a component once and assign deterministic IDs in pre-order.
    #[must_use]
    pub fn new(builder: B, props: B::Props) -> Self {
        let state = builder.create_state(&props);
        let root = builder.build(&props, &state);
        Self::from_parts(builder, props, state, root)
    }

    /// Await async component setup once and assign deterministic IDs.
    ///
    /// Builders resolve their nested child templates inside `mount`.
    pub async fn mount(builder: B, props: B::Props) -> Self {
        let (state, root) = builder.mount(&props).await;
        Self::from_parts(builder, props, state, root)
    }

    fn from_parts(builder: B, props: B::Props, state: B::State, root: ComponentNode) -> Self {
        let assignment = assign_ids(&root);
        Self {
            builder,
            props,
            state,
            root,
            assignment,
        }
    }

    /// Replace component state and emit updates without rebuilding the tree.
    pub fn update(&mut self, new_state: &B::State) -> Vec<ComponentMessage>
    where
        B::State: Clone,
    {
        self.state = new_state.clone();
        let messages = self
            .builder
            .update(&self.props, &mut self.state, &self.assignment);
        if let Some(root) = self.builder.root(&self.state) {
            self.root = root;
        }
        messages
    }

    /// Current component state.
    #[must_use]
    pub const fn state(&self) -> &B::State {
        &self.state
    }

    /// Current deterministic ID assignment.
    #[must_use]
    pub const fn assignment(&self) -> &IdAssignment {
        &self.assignment
    }
}

fn assign_ids(root: &ComponentNode) -> IdAssignment {
    fn assign_node(
        node: &ComponentNode,
        parent_path: Option<&str>,
        index: usize,
        next_id: &mut u64,
    ) -> IdAssignment {
        let render_id = RenderId::new(*next_id);
        *next_id += 1;
        let mut assignment = parent_path.map_or_else(
            || IdAssignment::new_root(render_id),
            |path| IdAssignment::new_child(path, index, None, render_id),
        );
        assignment.component_type.clone_from(&node.component_type);
        assignment.props = node.props.clone();
        assignment.children = node
            .children
            .iter()
            .enumerate()
            .map(|(child_index, child)| {
                assign_node(child, Some(&assignment.static_path), child_index, next_id)
            })
            .collect();
        assignment.named = node
            .named
            .iter()
            .map(|named| {
                let child = assign_node(
                    &named.node,
                    Some(&assignment.static_path),
                    named.index.unwrap_or(0),
                    next_id,
                );
                NamedAssignment {
                    property: named.property.clone(),
                    index: named.index,
                    props: named.props.clone(),
                    assignment: child,
                }
            })
            .collect();
        assignment
    }

    assign_node(root, None, 0, &mut 1)
}

/// A server-side handler for one component action event.
pub type ActionHandler = Arc<dyn Fn(&a2ui::ActionEvent) + Send + Sync>;

/// A mounted component connected to a pure renderer and a message transport.
pub struct ReactiveInstance<B, R, T>
where
    B: ComponentBuilder,
    R: Renderer<ErasedReactive>,
    T: Transport,
{
    component: ComponentInstance<B>,
    renderer: R,
    transport: T,
    initial_output: RenderOutput<R::Message>,
    actions: HashMap<String, ActionHandler>,
}

impl<B, R, T> fmt::Debug for ReactiveInstance<B, R, T>
where
    B: ComponentBuilder,
    R: Renderer<ErasedReactive>,
    T: Transport,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReactiveInstance")
            .field("assignment", &self.component.assignment)
            .finish_non_exhaustive()
    }
}

impl<B, R, T> ReactiveInstance<B, R, T>
where
    B: ComponentBuilder,
    R: Renderer<ErasedReactive>,
    T: Transport,
{
    /// Mount a component and retain its initial renderer output.
    ///
    /// # Errors
    ///
    /// Returns an error when the renderer cannot create the initial snapshot.
    pub fn new(
        builder: B,
        props: B::Props,
        renderer: R,
        transport: T,
    ) -> Result<Self, InstanceError> {
        let mut component = ComponentInstance::new(builder, props);
        let initial_output = renderer.snapshot(&component.root, component.assignment.clone())?;
        component.assignment = initial_output.assignment.clone();
        Ok(Self {
            component,
            renderer,
            transport,
            initial_output,
            actions: HashMap::new(),
        })
    }

    /// Mount a component after awaiting its async setup.
    ///
    /// # Errors
    ///
    /// Returns an error when the renderer cannot create the initial snapshot.
    pub async fn mount(
        builder: B,
        props: B::Props,
        renderer: R,
        transport: T,
    ) -> Result<Self, InstanceError> {
        let mut component = ComponentInstance::mount(builder, props).await;
        let initial_output = renderer.snapshot(&component.root, component.assignment.clone())?;
        component.assignment = initial_output.assignment.clone();
        Ok(Self {
            component,
            renderer,
            transport,
            initial_output,
            actions: HashMap::new(),
        })
    }

    /// Registers a handler for one component action event name.
    pub fn on_action(
        &mut self,
        name: impl Into<String>,
        handler: impl Fn(&a2ui::ActionEvent) + Send + Sync + 'static,
    ) {
        self.actions.insert(name.into(), Arc::new(handler));
    }

    /// Handles one standard renderer-to-agent message and returns the messages it produces.
    ///
    /// # Errors
    ///
    /// Returns an error when rendering or transport fails.
    pub fn handle_message(
        &mut self,
        message: &a2ui::RendererToAgentMessage,
    ) -> Result<Vec<R::Message>, InstanceError>
    where
        B::State: Clone,
    {
        let a2ui::RendererToAgentMessage::Action(action) = message else {
            return Ok(Vec::new());
        };
        flush_microtasks();
        if let Some(handler) = self.actions.get(&action.action.name).cloned() {
            handler(&action.action);
        }
        flush_microtasks();
        let state = self.component.state().clone();
        let messages = self.component.update(&state);
        let mut output = self.render(messages)?;
        self.drain_remote(&mut output)?;
        Ok(output.messages)
    }

    /// Initial mount output produced by the renderer.
    #[must_use]
    pub const fn initial_output(&self) -> &RenderOutput<R::Message> {
        &self.initial_output
    }

    /// Current component state.
    #[must_use]
    pub const fn state(&self) -> &B::State {
        self.component.state()
    }

    /// Update state, render local changes, send them, and drain remote changes.
    ///
    /// # Errors
    ///
    /// Returns an error when rendering or transport fails.
    pub fn update(
        &mut self,
        new_state: &B::State,
    ) -> Result<RenderOutput<R::Message>, InstanceError>
    where
        B::State: Clone,
    {
        flush_microtasks();
        let messages = self.component.update(new_state);
        self.transport
            .send(TransportMessage::Update(messages.clone()))?;
        let mut output = self.render(messages)?;
        self.drain_remote(&mut output)?;
        Ok(output)
    }

    /// Rebuild mount output from the stored tree and current signal values.
    ///
    /// This does not re-evaluate the component builder.
    ///
    /// # Errors
    ///
    /// Returns an error when the renderer cannot create the snapshot.
    pub fn snapshot(&self) -> Result<RenderOutput<R::Message>, InstanceError> {
        Ok(self
            .renderer
            .snapshot(&self.component.root, self.component.assignment.clone())?)
    }

    fn render(
        &mut self,
        messages: Vec<ComponentMessage>,
    ) -> Result<RenderOutput<R::Message>, InstanceError> {
        let output = self.renderer.render(RenderInput::new(
            messages,
            self.component.assignment.clone(),
        ))?;
        self.component.assignment = output.assignment.clone();
        Ok(output)
    }

    fn drain_remote(&mut self, output: &mut RenderOutput<R::Message>) -> Result<(), InstanceError> {
        while let Some(message) = self.transport.try_receive()? {
            match message {
                TransportMessage::Update(messages) => {
                    let mut remote_output = self.render(messages)?;
                    output.assignment = remote_output.assignment.clone();
                    output.messages.append(&mut remote_output.messages);
                }
                TransportMessage::Control(TransportControl::Snapshot) => {
                    let mut snapshot = self.snapshot()?;
                    output.assignment = snapshot.assignment.clone();
                    output.messages.append(&mut snapshot.messages);
                }
                TransportMessage::Control(TransportControl::Close) => break,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer::NoopRenderer;
    use crate::transport::InMemoryTransport;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Clone, Debug, PartialEq)]
    struct TestState {
        value: i32,
    }

    #[derive(Debug)]
    struct TestBuilder {
        builds: Arc<AtomicUsize>,
    }

    impl ComponentBuilder for TestBuilder {
        type Props = TestState;
        type State = TestState;

        fn create_state(&self, props: &Self::Props) -> Self::State {
            props.clone()
        }

        fn build(&self, _props: &Self::Props, state: &Self::State) -> ComponentNode {
            self.builds.fetch_add(1, Ordering::Relaxed);
            ComponentNode::new("Column").with_child(
                ComponentNode::new("Text").with_props(serde_json::json!({"value": state.value})),
            )
        }

        fn update(
            &self,
            _props: &Self::Props,
            state: &mut Self::State,
            _assignment: &IdAssignment,
        ) -> Vec<ComponentMessage> {
            vec![ComponentMessage::UpdateData {
                path: "/value".to_string(),
                value: serde_json::json!(state.value),
            }]
        }
    }

    type TestInstance =
        ReactiveInstance<TestBuilder, NoopRenderer<ErasedReactive>, InMemoryTransport>;

    fn instance() -> (TestInstance, InMemoryTransport, Arc<AtomicUsize>) {
        let (local, remote) = InMemoryTransport::pair();
        let builds = Arc::new(AtomicUsize::new(0));
        let instance = ReactiveInstance::new(
            TestBuilder {
                builds: Arc::clone(&builds),
            },
            TestState { value: 1 },
            NoopRenderer::new(),
            local,
        )
        .unwrap();
        (instance, remote, builds)
    }

    #[test]
    fn mount_assigns_deterministic_preorder_ids() {
        let (instance, _remote, builds) = instance();
        let assignment = instance.component.assignment();

        assert_eq!(
            assignment.all_ids(),
            vec![RenderId::new(1), RenderId::new(2)]
        );
        assert_eq!(assignment.children[0].static_path, "root[0]");
        assert_eq!(builds.load(Ordering::Relaxed), 1);
        assert_eq!(instance.initial_output().messages.len(), 0);
    }

    #[test]
    fn update_renders_and_sends_without_rebuilding() {
        let (mut instance, remote, builds) = instance();

        let output = instance.update(&TestState { value: 2 }).unwrap();

        assert_eq!(output.messages.len(), 1);
        assert_eq!(
            remote.try_receive().unwrap(),
            Some(TransportMessage::Update(output.messages))
        );
        assert_eq!(builds.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn update_drains_remote_messages() {
        let (mut instance, remote, _builds) = instance();
        remote
            .send(TransportMessage::Update(vec![
                ComponentMessage::UpdateData {
                    path: "/remote".to_string(),
                    value: serde_json::json!(3),
                },
            ]))
            .unwrap();

        let output = instance.update(&TestState { value: 2 }).unwrap();

        assert_eq!(output.messages.len(), 2);
        assert_eq!(
            output.messages[1],
            ComponentMessage::UpdateData {
                path: "/remote".to_string(),
                value: serde_json::json!(3),
            }
        );
    }

    #[test]
    fn snapshot_reuses_the_built_tree() {
        let (instance, _remote, builds) = instance();

        let snapshot = instance.snapshot().unwrap();

        assert_eq!(snapshot.assignment, instance.component.assignment);
        assert_eq!(builds.load(Ordering::Relaxed), 1);
    }
}
