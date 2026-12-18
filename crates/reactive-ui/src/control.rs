//! Control-flow components: `Show` swaps branches, `For` diffs keyed lists.
//!
//! Both are ordinary component builders. They carry no renderer or catalog
//! support: they emit the same component messages as every other component.

use crate::builder::{
    ComponentBuilder, ComponentMessage, ComponentNode, IdAssignment, NodeUpdate, NodeUpdater,
};
use crate::children::{Child, IntoChild};
use crate::platform::{MaybeSend, MaybeSync};
use crate::signal::{ErasedReactive, Reactive};
use crate::template::{ChildTemplate, ComponentMount};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::fmt;
use std::mem;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// A value that becomes one child component of a control-flow component.
pub trait IntoBranch {
    /// Convert this value into one child component.
    fn into_branch(self) -> Child;
}

impl IntoBranch for Child {
    fn into_branch(self) -> Child {
        self
    }
}

impl IntoBranch for ChildTemplate {
    fn into_branch(self) -> Child {
        Child::Template(self)
    }
}

impl<B> IntoBranch for B
where
    B: ComponentBuilder<Props = B> + Clone + 'static,
{
    fn into_branch(self) -> Child {
        self.into_child()
    }
}

/// Builds a nested component template from any builder and its props.
pub fn child_template<B>(builder: B, props: B::Props) -> ChildTemplate
where
    B: ComponentBuilder + Clone + 'static,
    B::Props: 'static,
{
    ChildTemplate::from_builder(builder, props)
}

fn lock<T>(inner: &Mutex<T>) -> MutexGuard<'_, T> {
    inner.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One `Show` branch and the live subtree it mounts.
///
/// The subtree is the node the tree last built for this branch. A swap hands the
/// mounted node back to the branch it belongs to, so every branch resumes from
/// its own live subtree instead of a copy taken at mount time.
struct ShowBranch {
    node: Option<ComponentNode>,
}

impl ShowBranch {
    /// One branch that is already built, or a branch that still awaits a mount.
    fn new(child: &Child) -> Self {
        match child {
            Child::Node(node) => Self {
                node: Some(node.clone()),
            },
            Child::Template(_) => Self { node: None },
        }
    }

    /// The subtree this branch mounts.
    fn node(&self) -> ComponentNode {
        self.node
            .clone()
            .unwrap_or_else(|| ComponentNode::new("Pending"))
    }
}

/// One branch state, awaiting the child only when it is a template.
async fn resolve_branch(child: Child) -> ShowBranch {
    let node = resolve_child(child).await;
    ShowBranch { node: Some(node) }
}

/// A branch shared by the `Show` builder and its node updater.
struct ShowInner {
    when: ErasedReactive,
    then: ShowBranch,
    else_: Option<ShowBranch>,
    current: bool,
}

impl ShowInner {
    /// The subtree the signal currently selects.
    fn active(&self) -> ComponentNode {
        let branch = if self.current {
            Some(&self.then)
        } else {
            self.else_.as_ref()
        };
        // A hidden branch without an else template mounts an empty container, so
        // the slot keeps a valid catalog component instead of rendering the
        // branch it hides.
        branch.map_or_else(|| ComponentNode::new("Column"), ShowBranch::node)
    }
}

/// `Show` component state.
#[derive(Clone)]
pub struct ShowState {
    inner: Arc<Mutex<ShowInner>>,
}

/// Mount one branch child, awaiting it only when it is a template.
async fn resolve_child(child: Child) -> ComponentNode {
    match child {
        Child::Node(node) => node,
        Child::Template(template) => template.future().await,
    }
}

/// The active branch node, carrying the updater that swaps it later.
fn showing(state: &ShowState) -> ComponentNode {
    let inner = Arc::clone(&state.inner);
    let node = lock(&state.inner).active();
    let branch = node.updater.clone();
    node.with_updater(Arc::new(ShowUpdater { inner, branch }))
}

impl fmt::Debug for ShowState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ShowState").finish_non_exhaustive()
    }
}

struct ShowUpdater {
    inner: Arc<Mutex<ShowInner>>,
    /// The active branch's own control-flow updater, when it has one.
    ///
    /// `Show` stays transparent: its node is the active branch. Between swaps
    /// the branch updater keeps working, so a `For` or a nested `Show` inside
    /// the branch still emits its own updates.
    branch: Option<Arc<dyn NodeUpdater>>,
}

impl NodeUpdater for ShowUpdater {
    fn update(&self, node: &mut ComponentNode, assignment: &IdAssignment) -> NodeUpdate {
        if let Some(branch) = swap_branch(&self.inner, Some(node)) {
            let branch_updater = branch.updater.clone();
            *node = branch.clone().with_updater(Arc::new(Self {
                inner: Arc::clone(&self.inner),
                branch: branch_updater,
            }));
            // The branch that mounts now reads `@path` props, so its values
            // reach the renderer data model before the component list that
            // mounts it.
            let mut messages = branch.binding_updates();
            messages.push(ComponentMessage::ReplaceSubtree {
                component_id: assignment.render_id,
                node: branch.to_data(),
            });
            return NodeUpdate::Replaced(messages);
        }
        self.branch.as_ref().map_or(NodeUpdate::Quiet, |updater| {
            updater.update(node, assignment)
        })
    }
}

/// Swaps the active branch when the signal changed, and returns the new branch.
///
/// The mounted node is handed back to the branch it belongs to before the swap,
/// so the branch it leaves keeps the subtree the tree just built, and the branch
/// it enters resumes from that live subtree.
fn swap_branch(
    inner: &Mutex<ShowInner>,
    node: Option<&mut ComponentNode>,
) -> Option<ComponentNode> {
    let mut inner = lock(inner);
    let Value::Bool(current) = inner.when.to_value() else {
        return None;
    };
    if current == inner.current {
        return None;
    }
    inner.current = current;
    if current {
        if let Some(else_) = inner.else_.as_mut()
            && let Some(node) = node
        {
            else_.node = Some(node.clone());
        }
        Some(inner.then.node())
    } else {
        if let Some(node) = node {
            inner.then.node = Some(node.clone());
        }
        Some(
            inner
                .else_
                .as_ref()
                .map_or_else(|| ComponentNode::new("Column"), ShowBranch::node),
        )
    }
}

/// `Show` builder: mounts one branch and swaps it when the signal changes.
#[derive(Clone, Debug, Default)]
pub struct ShowBuilder {
    when: Option<ErasedReactive>,
    then: Option<Child>,
    else_: Option<Child>,
}

impl ShowBuilder {
    /// Create a `Show` for one branch signal.
    #[must_use]
    pub fn new(when: impl Reactive) -> Self {
        Self {
            when: Some(ErasedReactive::new(when)),
            then: None,
            else_: None,
        }
    }

    /// Set the branch used when the signal is true.
    #[must_use]
    pub fn then(mut self, branch: impl IntoBranch) -> Self {
        self.then = Some(branch.into_branch());
        self
    }

    /// Set the branch used when the signal is false.
    #[must_use]
    pub fn else_(mut self, branch: impl IntoBranch) -> Self {
        self.else_ = Some(branch.into_branch());
        self
    }

    /// The branch signal.
    fn when(&self) -> ErasedReactive {
        self.when
            .clone()
            .expect("ShowBuilder requires a branch signal")
    }

    /// The branch used when the signal is true.
    const fn then_child(&self) -> &Child {
        self.then
            .as_ref()
            .expect("ShowBuilder requires a then branch")
    }

    /// The current branch value of one signal.
    fn current(when: &ErasedReactive) -> bool {
        match when.to_value() {
            Value::Bool(current) => current,
            _ => true,
        }
    }

    /// The branch state, resolved without awaiting a child template.
    #[must_use]
    fn state(&self) -> ShowState {
        let when = self.when();
        let then = ShowBranch::new(self.then_child());
        let else_ = self.else_.as_ref().map(ShowBranch::new);
        let current = Self::current(&when);
        ShowState {
            inner: Arc::new(Mutex::new(ShowInner {
                when: ErasedReactive::new(when),
                then,
                else_,
                current,
            })),
        }
    }

    /// The branch state, awaiting every branch template that needs it.
    async fn resolve(&self) -> ShowState {
        let when = self.when();
        let current = Self::current(&when);
        let then = resolve_branch(self.then_child().clone()).await;
        let else_ = match self.else_.clone() {
            Some(else_) => Some(resolve_branch(else_).await),
            None => None,
        };
        ShowState {
            inner: Arc::new(Mutex::new(ShowInner {
                when: ErasedReactive::new(when),
                then,
                else_,
                current,
            })),
        }
    }
}

impl ComponentBuilder for ShowBuilder {
    type Props = Self;
    type State = ShowState;

    fn builds_without_await(&self) -> bool {
        self.then.as_ref().is_some_and(Child::is_node)
            && self.else_.as_ref().is_none_or(Child::is_node)
    }

    fn create_state(&self, _props: &Self::Props) -> Self::State {
        self.state()
    }

    fn build(&self, _props: &Self::Props, state: &Self::State) -> ComponentNode {
        showing(state)
    }

    fn mount(&self, _props: &Self::Props) -> ComponentMount<Self::State> {
        let builder = self.clone();
        Box::pin(async move {
            let state = builder.resolve().await;
            (state.clone(), showing(&state))
        })
    }

    fn update(
        &self,
        _props: &Self::Props,
        state: &mut Self::State,
        assignment: &IdAssignment,
    ) -> Vec<ComponentMessage> {
        let Some(branch) = swap_branch(&state.inner, None) else {
            return Vec::new();
        };
        let mut messages = branch.binding_updates();
        messages.push(ComponentMessage::ReplaceSubtree {
            component_id: assignment.render_id,
            node: branch.to_data(),
        });
        messages
    }

    fn root(&self, state: &Self::State) -> Option<ComponentNode> {
        Some(lock(&state.inner).active())
    }
}

/// State shared by the `For` builder and its node updater.
#[derive(Clone)]
pub struct ForState {
    inner: Arc<Mutex<ForInner>>,
}

/// The shared key function of a keyed list.
#[cfg(not(target_arch = "wasm32"))]
type RowKeyFn = Arc<dyn Fn(&Value) -> String + Send + Sync>;
/// The shared key function of a keyed list.
#[cfg(target_arch = "wasm32")]
type RowKeyFn = std::rc::Rc<dyn Fn(&Value) -> String>;

/// The shared row renderer of a keyed list.
#[cfg(not(target_arch = "wasm32"))]
type RowRenderFn = Arc<dyn Fn(&Value) -> ComponentNode + Send + Sync>;
/// The shared row renderer of a keyed list.
#[cfg(target_arch = "wasm32")]
type RowRenderFn = std::rc::Rc<dyn Fn(&Value) -> ComponentNode>;

#[cfg(not(target_arch = "wasm32"))]
fn row_key_fn(key: impl Fn(&Value) -> String + Send + Sync + 'static) -> RowKeyFn {
    Arc::new(key)
}

#[cfg(target_arch = "wasm32")]
fn row_key_fn(key: impl Fn(&Value) -> String + 'static) -> RowKeyFn {
    std::rc::Rc::new(key)
}

#[cfg(not(target_arch = "wasm32"))]
fn row_render_fn(render: impl Fn(&Value) -> ComponentNode + Send + Sync + 'static) -> RowRenderFn {
    Arc::new(render)
}

#[cfg(target_arch = "wasm32")]
fn row_render_fn(render: impl Fn(&Value) -> ComponentNode + 'static) -> RowRenderFn {
    std::rc::Rc::new(render)
}

/// One keyed list row kept between updates.
#[derive(Clone)]
struct ForRow {
    key: String,
    node: ComponentNode,
}

struct ForInner {
    items: ErasedReactive,
    key: RowKeyFn,
    render: RowRenderFn,
    /// The mounted rows. The keys mirror the container's live children, and the
    /// nodes mirror the live subtrees after every pass.
    rows: Vec<ForRow>,
}

impl ForInner {
    /// Render one child node per current list item.
    fn row_nodes(&self) -> Vec<ComponentNode> {
        let Value::Array(items) = self.items.to_value() else {
            return Vec::new();
        };
        items.iter().map(|item| (self.render)(item)).collect()
    }

    /// Capture the keys of the current list in mount order.
    fn capture_keys(&mut self) {
        let rows = self.row_nodes();
        let keys = match self.items.to_value() {
            Value::Array(items) => items.iter().map(|item| (self.key)(item)).collect(),
            _ => Vec::new(),
        };
        self.rows = keys
            .into_iter()
            .zip(rows)
            .map(|(key, node)| ForRow { key, node })
            .collect();
    }
}

impl fmt::Debug for ForState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ForState").finish_non_exhaustive()
    }
}

struct ForUpdater {
    inner: Arc<Mutex<ForInner>>,
}

impl NodeUpdater for ForUpdater {
    // The row lock serializes the whole diff: the keys, the row list, and the
    // rendered nodes must stay consistent with each other.
    #[allow(
        clippy::significant_drop_tightening,
        reason = "the diff holds the row lock"
    )]
    fn update(&self, node: &mut ComponentNode, assignment: &IdAssignment) -> NodeUpdate {
        let items = {
            let inner = lock(&self.inner);
            match inner.items.to_value() {
                Value::Array(items) => items,
                _ => return NodeUpdate::Quiet,
            }
        };
        let mut inner = lock(&self.inner);
        let keys = items
            .iter()
            .map(|item| (inner.key)(item))
            .collect::<Vec<_>>();
        // The mounted rows describe what the renderer holds. The node's children
        // are the live subtrees while the container is mounted, but a fresh
        // build renders the current rows, so resume from the mounted rows
        // whenever the two lists no longer describe the same rows.
        let mut rows = mem::take(&mut inner.rows);
        let mut children = if node.children.len() == rows.len() {
            mem::take(&mut node.children)
        } else {
            rows.iter().map(|row| row.node.clone()).collect()
        };
        let mut messages = Vec::new();
        // A row that mounts now reads `@path` props, so its values reach the
        // renderer data model before the component list that mounts it.
        let mut mounted_data = Vec::new();

        // The keys and the container's live children are aligned. Both lists are
        // changed together, so the renderer's child list and the local key list
        // stay aligned as well.
        for index in (0..rows.len()).rev() {
            if keys.contains(&rows[index].key) {
                continue;
            }
            messages.push(ComponentMessage::RemoveChild {
                parent_id: assignment.render_id,
                child_index: index,
            });
            rows.remove(index);
            children.remove(index);
        }

        for (index, key) in keys.iter().enumerate() {
            match rows.iter().position(|row| &row.key == key) {
                Some(position) if position == index => {}
                Some(position) => {
                    let row = rows.remove(position);
                    rows.insert(index, row);
                    let child = children.remove(position);
                    children.insert(index, child);
                    messages.push(ComponentMessage::MoveChild {
                        parent_id: assignment.render_id,
                        from_index: position,
                        to_index: index,
                    });
                }
                None => {
                    let row = ForRow {
                        key: key.clone(),
                        node: (inner.render)(&items[index]),
                    };
                    rows.insert(index, row.clone());
                    children.insert(index, row.node.clone());
                    mounted_data.extend(row.node.binding_updates());
                    messages.push(ComponentMessage::AddChild {
                        parent_id: assignment.render_id,
                        child: row.node.to_data(),
                        index,
                    });
                }
            }
        }

        // The child nodes keep whatever their own updaters changed. Write them
        // back so the next pass and any state update resume from the live rows.
        for (row, child) in rows.iter_mut().zip(&children) {
            row.node.clone_from(child);
        }
        inner.rows = rows;
        node.children = children;
        if messages.is_empty() {
            NodeUpdate::Quiet
        } else {
            // The mounted rows seed their data first, then the child list that
            // reads it arrives.
            let mut output = mounted_data;
            output.extend(messages);
            // Add, move, and remove all reassign the row list in the renderer,
            // so rows are walked in the next pass with the fresh assignment.
            NodeUpdate::Replaced(output)
        }
    }
}

/// `For` builder: a keyed list that emits minimal add, move, and remove updates.
#[derive(Clone, Default)]
pub struct ForBuilder {
    inner: Option<Arc<Mutex<ForInner>>>,
    container: String,
}

impl ForBuilder {
    /// Create a keyed list from a list signal, a key function, and a render function.
    ///
    /// # Panics
    ///
    /// Panics when a list item is not serializable, which cannot happen because
    /// `Item` is serializable.
    pub fn new<Item, K, R>(items: impl Reactive, key: K, render: R) -> Self
    where
        Item: Clone + Serialize + DeserializeOwned + MaybeSend + MaybeSync + 'static,
        K: Fn(&Item) -> String + MaybeSend + MaybeSync + 'static,
        R: Fn(&Item) -> ComponentNode + MaybeSend + MaybeSync + 'static,
    {
        let items = ErasedReactive::new(items);
        let item_key = row_key_fn(move |value: &Value| {
            let item: Item =
                serde_json::from_value(value.clone()).expect("list items must be serializable");
            key(&item)
        });
        let item_render = row_render_fn(move |value: &Value| {
            let item: Item =
                serde_json::from_value(value.clone()).expect("list items must be serializable");
            render(&item)
        });
        Self {
            inner: Some(Arc::new(Mutex::new(ForInner {
                items,
                key: item_key,
                render: item_render,
                rows: Vec::new(),
            }))),
            container: "Column".to_owned(),
        }
    }

    /// Set the component type that holds the rows.
    #[must_use]
    pub fn container(mut self, container: impl Into<String>) -> Self {
        self.container = container.into();
        self
    }

    /// The container node holding one child per current list item.
    fn rows_node(&self, inner: &ForInner) -> ComponentNode {
        let mut node = ComponentNode::new(self.container.clone());
        node.children = inner.row_nodes();
        node
    }
}

impl fmt::Debug for ForBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ForBuilder")
            .field("container", &self.container)
            .finish_non_exhaustive()
    }
}

impl ComponentBuilder for ForBuilder {
    type Props = Self;
    type State = ForState;

    fn builds_without_await(&self) -> bool {
        false
    }

    fn create_state(&self, props: &Self::Props) -> Self::State {
        let inner = Arc::clone(props.inner.as_ref().expect("ForBuilder requires list rows"));
        let mut inner_state = lock(&inner);
        inner_state.capture_keys();
        drop(inner_state);
        ForState { inner }
    }

    fn build(&self, props: &Self::Props, state: &Self::State) -> ComponentNode {
        let inner = lock(&state.inner);
        let node = self.rows_node(&inner);
        drop(inner);
        node.with_updater(Arc::new(ForUpdater {
            inner: Arc::clone(&state.inner),
        }))
        .with_props(props_props(props))
    }

    fn mount(&self, props: &Self::Props) -> ComponentMount<Self::State> {
        let state = ComponentBuilder::create_state(self, props);
        let node = ComponentBuilder::build(self, props, &state);
        Box::pin(async move { (state, node) })
    }

    fn update(
        &self,
        props: &Self::Props,
        state: &mut Self::State,
        assignment: &IdAssignment,
    ) -> Vec<ComponentMessage> {
        let mut node = ComponentBuilder::build(self, props, state);
        match (ForUpdater {
            inner: Arc::clone(&state.inner),
        })
        .update(&mut node, assignment)
        {
            NodeUpdate::Quiet => Vec::new(),
            NodeUpdate::Messages(messages) | NodeUpdate::Replaced(messages) => messages,
        }
    }

    fn root(&self, state: &Self::State) -> Option<ComponentNode> {
        Some(self.rows_node(&lock(&state.inner)))
    }
}

/// The props of the container node. The container carries no properties of its own.
fn props_props(_props: &ForBuilder) -> Value {
    Value::Object(serde_json::Map::new())
}
