//! Mounted component state and the reactive test/runtime seam.

use crate::builder::{
    ComponentBuilder, ComponentMessage, ComponentNode, FunctionResult, IdAssignment,
    NamedAssignment, NodeUpdate, RenderError, RenderId, RenderInput, RenderOutput,
};
use crate::function::{FunctionContext, FunctionRegistry};
use crate::platform::{MaybeSend, MaybeSync};
use crate::renderer::Renderer;
use crate::signal::flush_microtasks;
use crate::signal::{ErasedReactive, Reactive};
use crate::transport::{Transport, TransportControl, TransportError, TransportMessage};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::pin::Pin;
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
    ///
    /// Every data update precedes the control-flow messages: a component list
    /// that mounts a new node carries `@path` props, and those paths must resolve
    /// in the renderer data model before the component list arrives. A value a
    /// control-flow component already emitted for a node it just mounted is not
    /// sent a second time.
    #[doc(hidden)]
    pub fn update(&mut self, assignment: &IdAssignment) -> Vec<ComponentMessage> {
        let mut messages = run_updaters(&mut self.root, assignment);
        messages.extend(self.changed_bindings());
        let (data, control_flow): (Vec<_>, Vec<_>) = messages
            .into_iter()
            .partition(|message| matches!(message, ComponentMessage::UpdateData { .. }));
        let mut ordered = Vec::with_capacity(data.len() + control_flow.len());
        for message in data {
            if !ordered.contains(&message) {
                ordered.push(message);
            }
        }
        ordered.extend(control_flow);
        ordered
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
        match updater.update(node, assignment) {
            // The replacement is rendered in this pass and keeps the assignment
            // the renderer returns, so its children are walked next pass.
            NodeUpdate::Replaced(emitted) => return emitted,
            NodeUpdate::Messages(emitted) => messages.extend(emitted),
            NodeUpdate::Quiet => {}
        }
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
        self.update_tree()
    }

    /// Run one update pass over the current state.
    pub fn update_tree(&mut self) -> Vec<ComponentMessage> {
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
#[cfg(not(target_arch = "wasm32"))]
pub type ActionHandler = Arc<dyn Fn(&a2ui::ActionEvent) + Send + Sync>;
/// A server-side handler for one component action event.
#[cfg(target_arch = "wasm32")]
pub type ActionHandler = std::rc::Rc<dyn Fn(&a2ui::ActionEvent)>;

#[cfg(not(target_arch = "wasm32"))]
fn action_handler(handler: impl Fn(&a2ui::ActionEvent) + Send + Sync + 'static) -> ActionHandler {
    Arc::new(handler)
}

#[cfg(target_arch = "wasm32")]
fn action_handler(handler: impl Fn(&a2ui::ActionEvent) + 'static) -> ActionHandler {
    std::rc::Rc::new(handler)
}

/// A future that returns one function result.
#[cfg(not(target_arch = "wasm32"))]
pub type CallFuture = Pin<Box<dyn Future<Output = FunctionResult> + Send>>;
/// A future that returns one function result.
#[cfg(target_arch = "wasm32")]
pub type CallFuture = Pin<Box<dyn Future<Output = FunctionResult>>>;

/// Executes one standard A2UI function call for a mounted surface.
pub trait FunctionExecutor: MaybeSend + MaybeSync {
    /// Runs the call and returns its result.
    fn execute(&self, call: &a2ui::FunctionCall) -> CallFuture;
}

/// Resolves one data-model path to its current value.
#[cfg(not(target_arch = "wasm32"))]
pub type PathResolver = Arc<dyn Fn(&str) -> Option<Value> + Send + Sync>;
/// Resolves one data-model path to its current value.
#[cfg(target_arch = "wasm32")]
pub type PathResolver = std::rc::Rc<dyn Fn(&str) -> Option<Value>>;

#[cfg(not(target_arch = "wasm32"))]
fn path_resolver(resolve: impl Fn(&str) -> Option<Value> + Send + Sync + 'static) -> PathResolver {
    Arc::new(resolve)
}

#[cfg(target_arch = "wasm32")]
fn path_resolver(resolve: impl Fn(&str) -> Option<Value> + 'static) -> PathResolver {
    std::rc::Rc::new(resolve)
}

/// Runs function calls through one registry and one application context.
pub struct RegistryExecutor<C>
where
    C: MaybeSend + MaybeSync + 'static,
{
    registry: FunctionRegistry<C>,
    context: C,
    surface_id: String,
    resolve: Option<PathResolver>,
}

impl<C> fmt::Debug for RegistryExecutor<C>
where
    C: MaybeSend + MaybeSync + 'static,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RegistryExecutor")
            .field("surface_id", &self.surface_id)
            .finish_non_exhaustive()
    }
}

impl<C> RegistryExecutor<C>
where
    C: MaybeSend + MaybeSync + 'static,
{
    /// Create an executor for one surface.
    pub fn new(surface_id: impl Into<String>, registry: FunctionRegistry<C>, context: C) -> Self {
        Self {
            registry,
            context,
            surface_id: surface_id.into(),
            resolve: None,
        }
    }

    /// Resolve data-binding arguments from the application state.
    #[must_use]
    pub fn with_resolver(
        mut self,
        resolve: impl Fn(&str) -> Option<Value> + MaybeSend + MaybeSync + 'static,
    ) -> Self {
        self.resolve = Some(path_resolver(resolve));
        self
    }

    /// The catalog of a call, or the surface catalog when the call names none.
    fn catalog(&self, call: &a2ui::FunctionCall) -> String {
        call.catalog_id
            .clone()
            .unwrap_or_else(|| self.surface_id.clone())
    }

    /// Resolve one call argument against the data model.
    fn resolve_argument(&self, value: &Value) -> Value {
        let Some(path) = value.get("@path").and_then(Value::as_str) else {
            return value.clone();
        };
        self.resolve
            .as_ref()
            .and_then(|resolve| resolve(path))
            .unwrap_or_else(|| value.clone())
    }
}

impl<C> FunctionExecutor for RegistryExecutor<C>
where
    C: Clone + MaybeSend + MaybeSync + 'static,
{
    fn execute(&self, call: &a2ui::FunctionCall) -> CallFuture {
        let args = call
            .args
            .iter()
            .map(|(name, value)| (name.clone(), self.resolve_argument(value)))
            .collect::<serde_json::Map<_, _>>();
        let context =
            FunctionContext::new(self.surface_id.clone(), call_id(call), self.context.clone());
        self.registry.execute(
            &self.catalog(call),
            &call.name,
            Value::Object(args),
            context,
        )
    }
}

/// The correlation ID of one call, or an empty string when the call has none.
fn call_id(call: &a2ui::FunctionCall) -> String {
    call.args
        .get("functionCallId")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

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
    functions: Option<Arc<dyn FunctionExecutor>>,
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
            functions: None,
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
            functions: None,
        })
    }

    /// Registers the executor that answers renderer-initiated function calls.
    pub fn with_functions(&mut self, functions: Arc<dyn FunctionExecutor>) {
        self.functions = Some(functions);
    }

    /// Registers a handler for one component action event name.
    pub fn on_action(
        &mut self,
        name: impl Into<String>,
        handler: impl Fn(&a2ui::ActionEvent) + MaybeSend + MaybeSync + 'static,
    ) {
        self.actions.insert(name.into(), action_handler(handler));
    }

    /// Handles one standard renderer-to-agent message and returns the messages it produces.
    ///
    /// # Errors
    ///
    /// Returns an error when rendering or transport fails.
    ///
    /// # Panics
    ///
    /// Panics when the renderer drops the function response it just rendered.
    pub async fn handle_message(
        &mut self,
        message: &a2ui::RendererToAgentMessage,
    ) -> Result<Vec<R::Message>, InstanceError>
    where
        B::State: Clone,
    {
        match message {
            a2ui::RendererToAgentMessage::Action(action) => {
                flush_microtasks();
                if let Some(handler) = self.actions.get(&action.action.name).cloned() {
                    handler(&action.action);
                }
                flush_microtasks();
                let messages = self.component.update_tree();
                // The caller receives the answer directly. Forwarding it to
                // the peer as well would duplicate every update.
                let mut output = self.refresh(messages, false)?;
                self.drain_remote(&mut output)?;
                Ok(output.messages)
            }
            a2ui::RendererToAgentMessage::CallAgentFunction(call) => {
                if let Some(expected) = self.renderer.surface_id()
                    && call.call_agent_function.surface_id() != expected
                {
                    let correlation_id = call.call_agent_function.function_call_id().to_owned();
                    let output = self.render(vec![ComponentMessage::FunctionResponse {
                        correlation_id,
                        result: FunctionResult::failure(a2ui::FunctionError {
                            code: "INVALID_FUNCTION_CALL".to_string(),
                            message: format!(
                                "call targets surface {}, but this instance mounts {expected}",
                                call.call_agent_function.surface_id()
                            ),
                        }),
                    }])?;
                    return Ok(output.messages);
                }
                let function = call.call_agent_function.call_function();
                let Some(executor) = self.functions.clone() else {
                    return Ok(Vec::new());
                };
                flush_microtasks();
                let result = executor.execute(function).await;
                flush_microtasks();
                let correlation_id = call.call_agent_function.function_call_id().to_owned();
                let messages = self.component.update_tree();
                let mut output = self.refresh(messages, false)?;
                output.messages.push(
                    self.render(vec![ComponentMessage::FunctionResponse {
                        correlation_id,
                        result,
                    }])?
                    .messages
                    .into_iter()
                    .next()
                    .expect("one response message"),
                );
                self.drain_remote(&mut output)?;
                Ok(output.messages)
            }
            a2ui::RendererToAgentMessage::RendererFunctionResponse(_)
            | a2ui::RendererToAgentMessage::Error(_) => Ok(Vec::new()),
        }
    }

    /// Initial mount output produced by the renderer.
    #[must_use]
    pub const fn initial_output(&self) -> &RenderOutput<R::Message> {
        &self.initial_output
    }

    /// The pure renderer driving this instance.
    #[must_use]
    pub const fn renderer(&self) -> &R {
        &self.renderer
    }

    /// Current component state.
    #[must_use]
    pub const fn state(&self) -> &B::State {
        self.component.state()
    }

    /// Number of update passes used to settle one refresh.
    const REFRESH_PASSES: usize = 16;

    /// Re-render until a pass reports no further change.
    ///
    /// Swapping a branch or a list row replaces part of the tree. The renderer
    /// answers with a fresh ID assignment, and the swapped-in subtree can
    /// change again in the next pass. Each pass is fed the assignment the
    /// renderer returned, so nested control flow settles. The pass count is
    /// bounded so a builder that always reports changes cannot block the
    /// caller.
    fn refresh(
        &mut self,
        mut messages: Vec<ComponentMessage>,
        forward_to_peer: bool,
    ) -> Result<RenderOutput<R::Message>, InstanceError> {
        let mut output = RenderOutput::new(Vec::new(), self.component.assignment.clone());
        for _ in 0..Self::REFRESH_PASSES {
            if messages.is_empty() {
                break;
            }
            let pass = self.render(messages.clone())?;
            if forward_to_peer {
                self.transport.send(TransportMessage::Update(messages))?;
            }
            output.assignment.clone_from(&pass.assignment);
            output.messages.extend(pass.messages);
            messages = self.component.update_tree();
        }
        Ok(output)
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
        let mut output = self.refresh(messages, true)?;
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
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Clone, Debug, PartialEq)]
    struct TestState {
        value: i32,
    }

    #[derive(Debug)]
    struct TestBuilder {
        builds: Arc<AtomicUsize>,
        reported: Arc<Mutex<Option<i32>>>,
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
            // Builders settle: a pass over unchanged state emits nothing, so
            // the instance can repeat passes until the tree is quiet.
            let changed = {
                let mut reported = self.reported.lock().expect("reported lock");
                let changed = *reported != Some(state.value);
                *reported = Some(state.value);
                changed
            };
            if !changed {
                return Vec::new();
            }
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
                reported: Arc::new(Mutex::new(None)),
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
    fn update_without_a_change_emits_nothing() {
        let (mut instance, remote, _builds) = instance();
        let first = instance.update(&TestState { value: 2 }).unwrap();
        assert_eq!(first.messages.len(), 1);
        assert!(remote.try_receive().unwrap().is_some());

        let second = instance.update(&TestState { value: 2 }).unwrap();

        assert_eq!(second.messages, Vec::new());
        assert!(remote.try_receive().unwrap().is_none());
    }

    #[test]
    fn snapshot_reuses_the_built_tree() {
        let (instance, _remote, builds) = instance();

        let snapshot = instance.snapshot().unwrap();

        assert_eq!(snapshot.assignment, instance.component.assignment);
        assert_eq!(builds.load(Ordering::Relaxed), 1);
    }
}
