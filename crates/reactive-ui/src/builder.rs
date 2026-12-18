//! `ComponentBuilder` trait, `ComponentNode`, `ComponentMessage`, `IdAssignment`, and `ReactiveBinding`.

use crate::platform::{MaybeSend, MaybeSync};
use crate::signal::{ErasedReactive, Reactive};
use crate::template::{ChildTemplate, ComponentMount};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt::{self, Debug};
use std::sync::Arc;

/// Unique render ID assigned deterministically by the renderer.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug)]
pub struct RenderId(pub u64);

impl RenderId {
    /// Create a new `RenderId` from a raw u64.
    #[must_use]
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// Get the inner u64 value.
    #[must_use]
    pub const fn get(&self) -> u64 {
        self.0
    }
}

impl From<u64> for RenderId {
    fn from(id: u64) -> Self {
        Self::new(id)
    }
}

impl fmt::Display for RenderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A reactive binding that connects a signal path to a reactive source.
/// Used for `@path` translation in the renderer.
#[derive(Clone, Debug)]
pub struct ReactiveBinding<R: Reactive = ErasedReactive> {
    /// The path in the component's data model (e.g., "count", "user.name").
    pub path: String,
    /// Component property driven by this binding. Defaults to `path`.
    pub property: Option<String>,
    /// The reactive source (Signal, Derived, etc.) that drives this binding.
    pub source: R,
}

impl ReactiveBinding<ErasedReactive> {
    /// Create a new reactive binding from any concrete signal type.
    pub fn new(path: impl Into<String>, source: impl Reactive) -> Self {
        Self {
            path: path.into(),
            property: None,
            source: ErasedReactive::new(source),
        }
    }

    /// Drive a component property whose name differs from the data path.
    #[must_use]
    pub fn property(mut self, property: impl Into<String>) -> Self {
        self.property = Some(property.into());
        self
    }
}

/// Serializable named child for use in messages.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NamedChildData {
    /// Component property that drives this child.
    pub property: String,
    /// Position inside a child-reference array property.
    pub index: Option<usize>,
    /// Entry props for child-reference properties.
    pub props: Value,
    /// The child node.
    pub node: ComponentNodeData,
}

/// Serializable version of `ComponentNode` for use in messages.
/// Does not contain reactive bindings.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ComponentNodeData {
    /// The component type name (e.g., "Column", "Button", "Text").
    pub component_type: String,
    /// Component properties as a JSON value.
    pub props: Value,
    /// Child nodes.
    pub children: Vec<Self>,
    /// Children driven by a named component property.
    pub named: Vec<NamedChildData>,
}

impl ComponentNodeData {
    /// Create a new component node data.
    pub fn new(component_type: impl Into<String>) -> Self {
        Self {
            component_type: component_type.into(),
            props: Value::Object(serde_json::Map::new()),
            children: Vec::new(),
            named: Vec::new(),
        }
    }

    /// Set the props for this node.
    #[must_use]
    pub fn with_props(mut self, props: Value) -> Self {
        self.props = props;
        self
    }

    /// Add a child node.
    #[must_use]
    pub fn with_child(mut self, child: Self) -> Self {
        self.children.push(child);
        self
    }
}

/// A child component driven by a named component property.
///
/// Components such as `Card` take one child through `child`, and components
/// such as `Tabs` take an array of entries through a property such as `tabs`.
#[derive(Clone, Debug)]
pub struct NamedChild<R: Reactive = ErasedReactive> {
    /// Component property that drives this child ("child", "trigger", "tabs").
    pub property: String,
    /// Position inside a child-reference array property.
    pub index: Option<usize>,
    /// Entry props for child-reference properties (for example a tab title).
    pub props: Value,
    /// The child node.
    pub node: ComponentNode<R>,
}

/// The child slot a pending template fills.
#[derive(Clone, Copy, Debug)]
pub enum PendingSlot {
    /// Position inside `ComponentNode::children`.
    Position(usize),
    /// Index inside `ComponentNode::named`.
    Named(usize),
}

/// A child component mounted as a nested async template.
#[derive(Clone)]
pub struct PendingChild {
    /// Child slot the resolved node replaces.
    pub slot: PendingSlot,
    /// The template awaiting resolution.
    pub template: ChildTemplate,
}

impl Debug for PendingChild {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PendingChild")
            .field("slot", &self.slot)
            .finish_non_exhaustive()
    }
}

/// The result of one node update pass.
#[derive(Debug)]
pub enum NodeUpdate {
    /// Nothing changed.
    Quiet,
    /// The node emitted messages for parts of its own subtree.
    Messages(Vec<ComponentMessage>),
    /// The node replaced its own subtree.
    ///
    /// The replacement is rendered by the renderer, which answers with a fresh
    /// ID assignment. Callers must not walk the new children with the
    /// assignment of this pass.
    Replaced(Vec<ComponentMessage>),
}

/// A node that changes its own subtree when signals change.
///
/// Control-flow components use this to swap branches and keyed lists without
/// asking their parent for anything.
pub trait NodeUpdater: MaybeSend + MaybeSync {
    /// Updates this node and reports what the renderer must apply.
    fn update(&self, node: &mut ComponentNode, assignment: &IdAssignment) -> NodeUpdate;
}

/// Virtual node in the component tree. No `id` field — renderer assigns deterministic IDs via `IdAssignment`.
#[derive(Clone)]
pub struct ComponentNode<R: Reactive = ErasedReactive> {
    /// The component type name (e.g., "Column", "Button", "Text").
    pub component_type: String,
    /// Component properties as a JSON value.
    pub props: Value,
    /// Child nodes of the default `children` property.
    pub children: Vec<Self>,
    /// Children driven by a named component property.
    pub named: Vec<NamedChild<R>>,
    /// Reactive bindings for `@path` translation.
    pub reactive_bindings: Vec<ReactiveBinding<R>>,
    /// Nested child templates resolved during mount.
    pub pending: Vec<PendingChild>,
    /// Control-flow updater that runs before binding diffing.
    pub updater: Option<Arc<dyn NodeUpdater>>,
}

impl<R: Reactive + Debug> Debug for ComponentNode<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ComponentNode")
            .field("component_type", &self.component_type)
            .field("props", &self.props)
            .field("children", &self.children)
            .field("named", &self.named)
            .field("reactive_bindings", &self.reactive_bindings)
            .field("pending", &self.pending)
            .field("updater", &self.updater.is_some())
            .finish_non_exhaustive()
    }
}

impl<R: Reactive> ComponentNode<R> {
    /// Create a new component node.
    pub fn new(component_type: impl Into<String>) -> Self {
        Self {
            component_type: component_type.into(),
            props: Value::Object(serde_json::Map::new()),
            children: Vec::new(),
            named: Vec::new(),
            reactive_bindings: Vec::new(),
            pending: Vec::new(),
            updater: None,
        }
    }

    /// Set the props for this node.
    #[must_use]
    pub fn with_props(mut self, props: Value) -> Self {
        self.props = props;
        self
    }

    /// Add a child node.
    #[must_use]
    pub fn with_child(mut self, child: Self) -> Self {
        self.children.push(child);
        self
    }

    /// Add multiple children.
    #[must_use]
    pub fn with_children(mut self, children: Vec<Self>) -> Self {
        self.children = children;
        self
    }

    /// One data update per reactive binding in this subtree.
    ///
    /// A subtree that mounts now carries `@path` props, so its values must reach
    /// the renderer data model before the component list that mounts it.
    #[must_use]
    pub fn binding_updates(&self) -> Vec<ComponentMessage> {
        let mut updates = Vec::new();
        self.collect_binding_updates(&mut updates);
        updates
    }

    /// Collect the data updates of this node and its children.
    fn collect_binding_updates(&self, updates: &mut Vec<ComponentMessage>) {
        for binding in &self.reactive_bindings {
            let path = if binding.path.starts_with('/') {
                binding.path.clone()
            } else {
                format!("/{}", binding.path)
            };
            updates.push(ComponentMessage::UpdateData {
                path,
                value: binding.source.to_value(),
            });
        }
        for child in &self.children {
            child.collect_binding_updates(updates);
        }
        for named in &self.named {
            named.node.collect_binding_updates(updates);
        }
    }

    /// Add a reactive binding.
    #[must_use]
    pub fn with_binding(mut self, binding: ReactiveBinding<R>) -> Self {
        self.reactive_bindings.push(binding);
        self
    }

    /// Add multiple reactive bindings.
    #[must_use]
    pub fn with_bindings(mut self, bindings: Vec<ReactiveBinding<R>>) -> Self {
        self.reactive_bindings = bindings;
        self
    }

    /// Add a child driven by a named component property.
    #[must_use]
    pub fn with_named_child(mut self, property: impl Into<String>, child: Self) -> Self {
        self.named.push(NamedChild::<R> {
            property: property.into(),
            index: None,
            props: Value::Null,
            node: child,
        });
        self
    }

    /// Add one entry of a child-reference array property.
    #[must_use]
    pub fn with_named_entry(
        mut self,
        property: impl Into<String>,
        index: usize,
        props: Value,
        child: Self,
    ) -> Self {
        self.named.push(NamedChild::<R> {
            property: property.into(),
            index: Some(index),
            props,
            node: child,
        });
        self
    }

    /// Attach a control-flow updater to this node.
    #[must_use]
    pub fn with_updater(mut self, updater: Arc<dyn NodeUpdater>) -> Self {
        self.updater = Some(updater);
        self
    }

    /// Reserve a child slot for a nested async component.
    #[must_use]
    pub fn with_child_template(mut self, template: ChildTemplate) -> Self {
        let index = self.children.len();
        self.children.push(Self::new("Pending"));
        self.pending.push(PendingChild {
            slot: PendingSlot::Position(index),
            template,
        });
        self
    }

    /// Reserve a named child slot for a nested async component.
    #[must_use]
    pub fn with_named_template(
        mut self,
        property: impl Into<String>,
        template: ChildTemplate,
    ) -> Self {
        let index = self.named.len();
        self.named.push(NamedChild::<R> {
            property: property.into(),
            index: None,
            props: Value::Null,
            node: Self::new("Pending"),
        });
        self.pending.push(PendingChild {
            slot: PendingSlot::Named(index),
            template,
        });
        self
    }

    /// Convert to a serializable `ComponentNodeData`.
    ///
    /// A reactive binding becomes the standard `@path` value its property reads,
    /// so a subtree that carries bindings stays valid when the message is
    /// applied to a remote renderer. The data model itself follows the
    /// `UpdateData` messages the tree emits.
    #[must_use]
    pub fn to_data(&self) -> ComponentNodeData {
        let mut props = self.props.as_object().cloned().unwrap_or_default();
        for binding in &self.reactive_bindings {
            let path = if binding.path.starts_with('/') {
                binding.path.clone()
            } else {
                format!("/{}", binding.path)
            };
            let property = binding.property.as_deref().unwrap_or(&binding.path);
            props.insert(property.to_owned(), serde_json::json!({"@path": path}));
        }
        ComponentNodeData {
            component_type: self.component_type.clone(),
            props: Value::Object(props),
            children: self.children.iter().map(Self::to_data).collect(),
            named: self
                .named
                .iter()
                .map(|named| NamedChildData {
                    property: named.property.clone(),
                    index: named.index,
                    props: named.props.clone(),
                    node: named.node.to_data(),
                })
                .collect(),
        }
    }
}

/// A named child assignment mirroring `NamedChild`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NamedAssignment {
    /// Component property that drives this child.
    pub property: String,
    /// Position inside a child-reference array property.
    pub index: Option<usize>,
    /// Entry props for child-reference properties.
    pub props: Value,
    /// The child assignment.
    pub assignment: IdAssignment,
}

/// Tree mirroring `ComponentNode` with `RenderId` assigned from static path + slot keys.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct IdAssignment {
    /// The render ID assigned to this node.
    pub render_id: RenderId,
    /// Component type at this node.
    pub component_type: String,
    /// Current component properties.
    pub props: Value,
    /// The static path from root (e.g., "root.content.list[0].item").
    pub static_path: String,
    /// Slot key for keyed children (e.g., list item key).
    pub slot_key: Option<String>,
    /// Child assignments.
    pub children: Vec<Self>,
    /// Named child assignments.
    pub named: Vec<NamedAssignment>,
}

impl IdAssignment {
    /// Create a new `IdAssignment` for a root node.
    #[must_use]
    pub fn new_root(render_id: RenderId) -> Self {
        Self {
            render_id,
            component_type: String::new(),
            props: Value::Object(serde_json::Map::new()),
            static_path: "root".to_string(),
            slot_key: None,
            children: Vec::new(),
            named: Vec::new(),
        }
    }

    /// Create a child assignment with the given static path and slot key.
    #[must_use]
    pub fn new_child(
        parent_path: &str,
        index: usize,
        slot_key: Option<String>,
        render_id: RenderId,
    ) -> Self {
        let static_path = slot_key.as_ref().map_or_else(
            || format!("{parent_path}[{index}]"),
            |key| format!("{parent_path}[{key}]"),
        );
        Self {
            render_id,
            component_type: String::new(),
            props: Value::Object(serde_json::Map::new()),
            static_path,
            slot_key,
            children: Vec::new(),
            named: Vec::new(),
        }
    }

    /// Add a child assignment.
    #[must_use]
    pub fn with_child(mut self, child: Self) -> Self {
        self.children.push(child);
        self
    }

    /// Add a named child assignment.
    #[must_use]
    pub fn with_named(
        mut self,
        property: impl Into<String>,
        index: Option<usize>,
        props: Value,
        assignment: Self,
    ) -> Self {
        self.named.push(NamedAssignment {
            property: property.into(),
            index,
            props,
            assignment,
        });
        self
    }

    /// Find an assignment by `render_id`.
    #[must_use]
    pub fn find_by_id(&self, id: RenderId) -> Option<&Self> {
        if self.render_id == id {
            return Some(self);
        }
        for child in &self.children {
            if let Some(found) = child.find_by_id(id) {
                return Some(found);
            }
        }
        for named in &self.named {
            if let Some(found) = named.assignment.find_by_id(id) {
                return Some(found);
            }
        }
        None
    }

    /// Find an assignment mutably by `render_id`.
    pub fn find_by_id_mut(&mut self, id: RenderId) -> Option<&mut Self> {
        if self.render_id == id {
            return Some(self);
        }
        for child in &mut self.children {
            if let Some(found) = child.find_by_id_mut(id) {
                return Some(found);
            }
        }
        for named in &mut self.named {
            if let Some(found) = named.assignment.find_by_id_mut(id) {
                return Some(found);
            }
        }
        None
    }

    /// Get all render IDs in this tree (pre-order).
    #[must_use]
    pub fn all_ids(&self) -> Vec<RenderId> {
        let mut ids = vec![self.render_id];
        for child in &self.children {
            ids.extend(child.all_ids());
        }
        for named in &self.named {
            ids.extend(named.assignment.all_ids());
        }
        ids
    }
}

/// Messages emitted by components to instruct the renderer.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", content = "data")]
pub enum ComponentMessage {
    /// Update component props.
    UpdateProps {
        component_id: RenderId,
        props: Value,
    },
    /// Add a child to a parent component.
    AddChild {
        parent_id: RenderId,
        child: ComponentNodeData,
        index: usize,
    },
    /// Remove a child from a parent component.
    RemoveChild {
        parent_id: RenderId,
        child_index: usize,
    },
    /// Replace a child at a specific index.
    ReplaceChild {
        parent_id: RenderId,
        index: usize,
        child: ComponentNodeData,
    },
    /// Move a child from one index to another.
    MoveChild {
        parent_id: RenderId,
        from_index: usize,
        to_index: usize,
    },
    /// Replace one component's props and its whole subtree.
    ReplaceSubtree {
        component_id: RenderId,
        node: ComponentNodeData,
    },
    /// Update data model at a path.
    UpdateData { path: String, value: Value },
    /// Call a function (client -> server).
    CallFunction {
        correlation_id: String,
        call: FunctionCall,
    },
    /// Function response (server -> client).
    FunctionResponse {
        correlation_id: String,
        result: FunctionResult,
    },
}

/// Function call payload.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FunctionCall {
    /// The function name.
    pub name: String,
    /// Optional catalog ID. The renderer's default catalog is used when absent.
    pub catalog_id: Option<String>,
    /// Function arguments as JSON.
    pub args: Value,
}

/// Function call result.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct FunctionResult {
    /// Whether the call succeeded.
    pub success: bool,
    /// Result value (if success).
    pub value: Option<Value>,
    /// Standard error code and message (if failure).
    pub error: Option<a2ui::FunctionError>,
}

impl FunctionResult {
    /// Create a success result.
    #[must_use]
    pub const fn success(value: Value) -> Self {
        Self {
            success: true,
            value: Some(value),
            error: None,
        }
    }

    /// Create an error result for a call the runtime cannot read.
    #[must_use]
    pub fn invalid_call(message: impl Into<String>) -> Self {
        Self::failure(a2ui::FunctionError::invalid_call(message))
    }

    /// Create an error result for a handler that ran and failed.
    #[must_use]
    pub fn execution_error(message: impl Into<String>) -> Self {
        Self::failure(a2ui::FunctionError::execution(message))
    }

    /// Create an error result for a call no handler answers.
    #[must_use]
    pub fn unknown_function(message: impl Into<String>) -> Self {
        Self::failure(a2ui::FunctionError::unknown_function(message))
    }

    /// Create an error result with a standard error code.
    #[must_use]
    pub const fn failure(error: a2ui::FunctionError) -> Self {
        Self {
            success: false,
            value: None,
            error: Some(error),
        }
    }
}

/// Input to the renderer pure function.
#[derive(Clone, Debug)]
pub struct RenderInput {
    /// Messages to process.
    pub messages: Vec<ComponentMessage>,
    /// Current ID assignment.
    pub assignment: IdAssignment,
}

impl RenderInput {
    /// Create a new render input.
    #[must_use]
    pub const fn new(messages: Vec<ComponentMessage>, assignment: IdAssignment) -> Self {
        Self {
            messages,
            assignment,
        }
    }
}

/// Output from the renderer pure function.
#[derive(Clone, Debug)]
pub struct RenderOutput<M = ComponentMessage> {
    /// Messages emitted by the renderer (to transport/host).
    pub messages: Vec<M>,
    /// Updated ID assignment.
    pub assignment: IdAssignment,
}

impl<M> RenderOutput<M> {
    /// Create a new render output.
    #[must_use]
    pub const fn new(messages: Vec<M>, assignment: IdAssignment) -> Self {
        Self {
            messages,
            assignment,
        }
    }
}

/// Error type for renderer operations.
#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    /// Component not found in assignment.
    #[error("component not found: {0}")]
    ComponentNotFound(RenderId),
    /// Invalid child index.
    #[error("invalid child index: {0}")]
    InvalidChildIndex(usize),
    /// Serialization error.
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    /// Generic render error.
    #[error("render error: {0}")]
    Other(String),
}

/// Trait implemented by all component builders (catalog + user-defined).
pub trait ComponentBuilder: MaybeSend + MaybeSync {
    /// Props type for this component.
    type Props: Clone + MaybeSend + MaybeSync;
    /// State type for this component (holds signals, derived, etc.).
    type State: MaybeSend + MaybeSync + 'static;

    /// Create initial state from props.
    fn create_state(&self, props: &Self::Props) -> Self::State;

    /// Mount the component, awaiting async setup once when needed.
    fn mount(&self, props: &Self::Props) -> ComponentMount<Self::State> {
        let state = self.create_state(props);
        let node = self.build(props, &state);
        Box::pin(async move { (state, node) })
    }

    /// Build the virtual node tree from props and state.
    fn build(&self, props: &Self::Props, state: &Self::State) -> ComponentNode;

    /// Whether `build` produces the full tree without awaiting setup.
    ///
    /// Components that need async setup return false. Nested children of those
    /// components are mounted as child templates instead of built eagerly.
    #[must_use]
    fn builds_without_await(&self) -> bool {
        true
    }

    /// Update the component: compute messages based on prop changes and state.
    fn update(
        &self,
        props: &Self::Props,
        state: &mut Self::State,
        assignment: &IdAssignment,
    ) -> Vec<ComponentMessage>;

    /// The current component tree, when the state can change it.
    ///
    /// Control-flow components override this so snapshots and later updates use
    /// the swapped subtree.
    #[must_use]
    fn root(&self, _state: &Self::State) -> Option<ComponentNode> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signal::Signal;
    use serde_json::json;

    /// Test that `IdAssignment` produces deterministic IDs from static paths.
    #[test]
    fn id_assignment_determinism() {
        let root_id = RenderId::new(1);
        let mut assignment = IdAssignment::new_root(root_id);

        // Add children with explicit render IDs (simulating deterministic assignment)
        let child1 = IdAssignment::new_child("root", 0, None, RenderId::new(2));
        let child2 = IdAssignment::new_child("root", 1, None, RenderId::new(3));
        assignment = assignment.with_child(child1).with_child(child2);

        // Add grandchild with slot key
        let grandchild =
            IdAssignment::new_child("root[0]", 0, Some("item-a".to_string()), RenderId::new(4));
        assignment.children[0] = assignment.children[0].clone().with_child(grandchild);

        // Verify static paths are deterministic
        assert_eq!(assignment.static_path, "root");
        assert_eq!(assignment.children[0].static_path, "root[0]");
        assert_eq!(assignment.children[1].static_path, "root[1]");
        assert_eq!(
            assignment.children[0].children[0].static_path,
            "root[0][item-a]"
        );
        assert_eq!(
            assignment.children[0].children[0].slot_key,
            Some("item-a".to_string())
        );

        // Verify all_ids collects correctly (pre-order traversal)
        let ids = assignment.all_ids();
        assert_eq!(ids.len(), 4);
        assert_eq!(ids[0], RenderId::new(1));
        assert_eq!(ids[1], RenderId::new(2));
        // child1's grandchild comes before child2 in pre-order
        assert_eq!(ids[2], RenderId::new(4));
        assert_eq!(ids[3], RenderId::new(3));
    }

    /// Test `IdAssignment::find_by_id` works correctly.
    #[test]
    fn id_assignment_find_by_id() {
        let root_id = RenderId::new(10);
        let mut assignment = IdAssignment::new_root(root_id);
        let child = IdAssignment::new_child("root", 0, None, RenderId::new(20));
        assignment = assignment.with_child(child);

        // Find root
        let found = assignment.find_by_id(RenderId::new(10));
        assert!(found.is_some());
        assert_eq!(found.unwrap().render_id, RenderId::new(10));

        // Find child
        let found = assignment.find_by_id(RenderId::new(20));
        assert!(found.is_some());
        assert_eq!(found.unwrap().render_id, RenderId::new(20));

        // Not found
        let found = assignment.find_by_id(RenderId::new(999));
        assert!(found.is_none());
    }

    /// Test `ComponentMessage` round-trip serialization.
    #[test]
    fn component_message_round_trip() {
        let messages = vec![
            ComponentMessage::UpdateProps {
                component_id: RenderId::new(1),
                props: json!({"title": "Hello"}),
            },
            ComponentMessage::UpdateData {
                path: "user.name".to_string(),
                value: json!("Alice"),
            },
            ComponentMessage::CallFunction {
                correlation_id: "42".to_owned(),
                call: FunctionCall {
                    name: "save".to_string(),
                    catalog_id: None,
                    args: json!({"value": 123}),
                },
            },
            ComponentMessage::FunctionResponse {
                correlation_id: "42".to_owned(),
                result: FunctionResult::success(json!({"ok": true})),
            },
            ComponentMessage::AddChild {
                parent_id: RenderId::new(1),
                child: ComponentNodeData::new("Text").with_props(json!({"content": "hi"})),
                index: 0,
            },
            ComponentMessage::RemoveChild {
                parent_id: RenderId::new(1),
                child_index: 0,
            },
            ComponentMessage::ReplaceChild {
                parent_id: RenderId::new(1),
                index: 0,
                child: ComponentNodeData::new("Text").with_props(json!({"content": "bye"})),
            },
            ComponentMessage::MoveChild {
                parent_id: RenderId::new(1),
                from_index: 0,
                to_index: 1,
            },
        ];

        for msg in &messages {
            let serialized = serde_json::to_string(msg).expect("serialize");
            let deserialized: ComponentMessage =
                serde_json::from_str(&serialized).expect("deserialize");
            assert_eq!(msg, &deserialized);
        }
    }

    /// Test `FunctionResult` helpers.
    #[test]
    fn function_result_helpers() {
        let success = FunctionResult::success(json!({"data": 123}));
        assert!(success.success);
        assert_eq!(success.value, Some(json!({"data": 123})));
        assert!(success.error.is_none());

        let error = FunctionResult::execution_error("something failed");
        assert!(!error.success);
        assert!(error.value.is_none());
        let failure = error.error.expect("failure carries an error");
        assert_eq!(failure.code, a2ui::FunctionError::EXECUTION_ERROR);
        assert_eq!(failure.message, "something failed");
    }

    /// Test `ReactiveBinding` creation.
    #[test]
    fn reactive_binding_creation() {
        let signal = Signal::new(42);
        let binding = ReactiveBinding::new("count", signal);
        assert_eq!(binding.path, "count");
        assert_eq!(binding.source.to_value(), serde_json::json!(42));
    }

    /// Test `ComponentNode` builder pattern.
    #[test]
    fn component_node_builder() {
        let signal = Signal::new("hello");
        let node = ComponentNode::new("Text")
            .with_props(json!({"content": "initial"}))
            .with_binding(ReactiveBinding::new("content", signal))
            .with_child(ComponentNode::new("Span"));

        assert_eq!(node.component_type, "Text");
        assert_eq!(node.props, json!({"content": "initial"}));
        assert_eq!(node.reactive_bindings.len(), 1);
        assert_eq!(node.children.len(), 1);
        assert_eq!(node.children[0].component_type, "Span");
    }

    #[test]
    fn reactive_bindings_accept_mixed_signal_types() {
        let count = Signal::new(1);
        let label = count.read_only().map(|value| format!("Count: {value}"));
        let node = ComponentNode::new("Column")
            .with_binding(ReactiveBinding::new("count", count))
            .with_binding(ReactiveBinding::new("label", label));

        assert_eq!(node.reactive_bindings[0].source.to_value(), json!(1));
        assert_eq!(
            node.reactive_bindings[1].source.to_value(),
            json!("Count: 1")
        );
    }

    /// Test `ComponentNode::to_data` conversion.
    #[test]
    fn component_node_to_data() {
        let signal = Signal::new("hello");
        let node = ComponentNode::new("Text")
            .with_props(json!({"content": "initial"}))
            .with_binding(ReactiveBinding::new("content", signal))
            .with_child(ComponentNode::new("Span"));

        let data = node.to_data();
        assert_eq!(data.component_type, "Text");
        // The binding becomes the standard data reference its property reads.
        assert_eq!(data.props, json!({"content": {"@path": "/content"}}));
        assert_eq!(data.children.len(), 1);
        assert_eq!(data.children[0].component_type, "Span");
    }

    /// Test RenderInput/Output creation.
    #[test]
    fn render_input_output() {
        let assignment = IdAssignment::new_root(RenderId::new(1));
        let input = RenderInput::new(vec![], assignment.clone());
        assert_eq!(input.messages.len(), 0);
        assert_eq!(input.assignment.render_id, RenderId::new(1));

        let output = RenderOutput::<ComponentMessage>::new(vec![], assignment);
        assert_eq!(output.messages.len(), 0);
        assert_eq!(output.assignment.render_id, RenderId::new(1));
    }
}
