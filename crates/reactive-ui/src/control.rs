//! Control-flow components: `Show` swaps branches, `For` diffs keyed lists.
//!
//! Both are ordinary component builders. They carry no renderer or catalog
//! support: they emit the same component messages as every other component.

use crate::builder::{
    ComponentBuilder, ComponentMessage, ComponentNode, IdAssignment, NodeUpdater,
};
use crate::platform::{MaybeSend, MaybeSync};
use crate::signal::{ErasedReactive, Reactive, ReadSignal, Signal};
use crate::template::{ChildTemplate, ComponentMount};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::fmt;
use std::mem;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// A value that becomes one child component of a control-flow component.
pub trait IntoBranch {
    /// Convert this value into a child template.
    fn into_branch(self) -> ChildTemplate;
}

impl IntoBranch for ChildTemplate {
    fn into_branch(self) -> ChildTemplate {
        self
    }
}

impl<B> IntoBranch for B
where
    B: ComponentBuilder<Props = B> + Clone + Send + Sync + 'static,
{
    fn into_branch(self) -> ChildTemplate {
        let props = self.clone();
        ChildTemplate::from_builder(self, props)
    }
}

/// Builds a nested component template from any builder and its props.
pub fn child_template<B>(builder: B, props: B::Props) -> ChildTemplate
where
    B: ComponentBuilder + Clone + Send + Sync + 'static,
    B::Props: Send + 'static,
{
    ChildTemplate::from_builder(builder, props)
}

fn lock<T>(inner: &Mutex<T>) -> MutexGuard<'_, T> {
    inner.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A branch shared by the `Show` builder and its node updater.
struct ShowInner {
    when: ErasedReactive,
    then: ComponentNode,
    else_: Option<ComponentNode>,
    current: bool,
}

impl ShowInner {
    fn active(&self) -> &ComponentNode {
        if self.current {
            &self.then
        } else {
            self.else_.as_ref().unwrap_or(&self.then)
        }
    }
}

/// `Show` component state.
#[derive(Clone)]
pub struct ShowState {
    inner: Arc<Mutex<ShowInner>>,
}

impl fmt::Debug for ShowState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ShowState").finish_non_exhaustive()
    }
}

struct ShowUpdater {
    inner: Arc<Mutex<ShowInner>>,
}

impl NodeUpdater for ShowUpdater {
    fn update(&self, node: &mut ComponentNode, assignment: &IdAssignment) -> Vec<ComponentMessage> {
        let branch = swap_branch(&self.inner);
        let Some(branch) = branch else {
            return Vec::new();
        };
        *node = branch.clone().with_updater(Arc::new(Self {
            inner: Arc::clone(&self.inner),
        }));
        vec![ComponentMessage::ReplaceSubtree {
            component_id: assignment.render_id,
            node: branch.to_data(),
        }]
    }
}

/// Swaps the active branch when the signal changed, and returns the new branch.
fn swap_branch(inner: &Mutex<ShowInner>) -> Option<ComponentNode> {
    let mut inner = lock(inner);
    let Value::Bool(current) = inner.when.to_value() else {
        return None;
    };
    if current == inner.current {
        return None;
    }
    inner.current = current;
    Some(inner.active().clone())
}

/// `Show` builder: mounts one branch and swaps it when the signal changes.
#[derive(Clone, Debug, Default)]
pub struct ShowBuilder {
    when: Option<ReadSignal<bool>>,
    then: Option<ChildTemplate>,
    else_: Option<ChildTemplate>,
}

impl ShowBuilder {
    /// Create a `Show` for one branch signal.
    #[must_use]
    pub const fn new(when: ReadSignal<bool>) -> Self {
        Self {
            when: Some(when),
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

    async fn resolve(&self) -> (ShowInner, ComponentNode) {
        let when = self
            .when
            .clone()
            .expect("ShowBuilder requires a branch signal");
        let then = self
            .then
            .clone()
            .expect("ShowBuilder requires a then branch");
        let else_ = self.else_.clone();
        let current = when.get();
        let then_node = then.future().await;
        let else_node = match else_ {
            Some(template) => Some(template.future().await),
            None => None,
        };
        let inner = ShowInner {
            when: ErasedReactive::new(when),
            then: then_node,
            else_: else_node,
            current,
        };
        let node = inner.active().clone();
        (inner, node)
    }
}

impl ComponentBuilder for ShowBuilder {
    type Props = Self;
    type State = ShowState;

    fn builds_without_await(&self) -> bool {
        false
    }

    fn create_state(&self, _props: &Self::Props) -> Self::State {
        ShowState {
            inner: Arc::new(Mutex::new(ShowInner {
                when: ErasedReactive::new(Signal::new(true).read_only()),
                then: ComponentNode::new("Pending"),
                else_: None,
                current: true,
            })),
        }
    }

    fn build(&self, _props: &Self::Props, state: &Self::State) -> ComponentNode {
        lock(&state.inner).active().clone()
    }

    fn mount(&self, _props: &Self::Props) -> ComponentMount<Self::State> {
        let builder = self.clone();
        Box::pin(async move {
            let (inner, node) = builder.resolve().await;
            let state = ShowState {
                inner: Arc::new(Mutex::new(inner)),
            };
            let node = node.with_updater(Arc::new(ShowUpdater {
                inner: Arc::clone(&state.inner),
            }));
            (state, node)
        })
    }

    fn update(
        &self,
        _props: &Self::Props,
        state: &mut Self::State,
        assignment: &IdAssignment,
    ) -> Vec<ComponentMessage> {
        let Some(branch) = swap_branch(&state.inner) else {
            return Vec::new();
        };
        vec![ComponentMessage::ReplaceSubtree {
            component_id: assignment.render_id,
            node: branch.to_data(),
        }]
    }

    fn root(&self, state: &Self::State) -> Option<ComponentNode> {
        Some(lock(&state.inner).active().clone())
    }
}

/// One keyed list row kept between updates.
#[derive(Clone)]
struct ForRow {
    key: String,
    node: ComponentNode,
}

/// State shared by the `For` builder and its node updater.
#[derive(Clone)]
pub struct ForState {
    inner: Arc<Mutex<ForInner>>,
}

struct ForInner {
    items: ErasedReactive,
    key: Arc<dyn Fn(&Value) -> String + Send + Sync>,
    render: Arc<dyn Fn(&Value) -> ComponentNode + Send + Sync>,
    rows: Vec<ForRow>,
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
    fn update(&self, node: &mut ComponentNode, assignment: &IdAssignment) -> Vec<ComponentMessage> {
        let items = {
            let inner = lock(&self.inner);
            match inner.items.to_value() {
                Value::Array(items) => items,
                _ => return Vec::new(),
            }
        };
        let mut inner = lock(&self.inner);
        let keys = items
            .iter()
            .map(|item| (inner.key)(item))
            .collect::<Vec<_>>();
        // The local row list mirrors the renderer's child list. Every message is
        // applied to both, so the indices stay aligned.
        let mut rows = mem::take(&mut inner.rows);
        let mut messages = Vec::new();

        for index in (0..rows.len()).rev() {
            if keys.contains(&rows[index].key) {
                continue;
            }
            messages.push(ComponentMessage::RemoveChild {
                parent_id: assignment.render_id,
                child_index: index,
            });
            rows.remove(index);
        }

        for (index, key) in keys.iter().enumerate() {
            match rows.iter().position(|row| &row.key == key) {
                Some(position) if position == index => {}
                Some(position) => {
                    let row = rows.remove(position);
                    rows.insert(index, row);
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
                    messages.push(ComponentMessage::AddChild {
                        parent_id: assignment.render_id,
                        child: row.node.to_data(),
                        index,
                    });
                }
            }
        }

        inner.rows = rows;
        node.children = inner.rows.iter().map(|row| row.node.clone()).collect();
        messages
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
    pub fn new<Item, K, R>(items: ReadSignal<Vec<Item>>, key: K, render: R) -> Self
    where
        Item: Clone + Serialize + DeserializeOwned + MaybeSend + MaybeSync + 'static,
        K: Fn(&Item) -> String + Send + Sync + 'static,
        R: Fn(&Item) -> ComponentNode + Send + Sync + 'static,
    {
        let items = ErasedReactive::new(items);
        let item_key = Arc::new(move |value: &Value| {
            let item: Item =
                serde_json::from_value(value.clone()).expect("list items must be serializable");
            key(&item)
        });
        let item_render = Arc::new(move |value: &Value| {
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

    /// The current rows as child nodes.
    fn rows_node(&self, inner: &ForInner) -> ComponentNode {
        let mut node = ComponentNode::new(self.container.clone());
        node.children = inner.rows.iter().map(|row| row.node.clone()).collect();
        node
    }

    /// Fills the initial rows from the list signal.
    fn fill_rows(inner: &mut ForInner) {
        let Value::Array(items) = inner.items.to_value() else {
            return;
        };
        inner.rows = items
            .iter()
            .map(|item| {
                let key = (inner.key)(item);
                ForRow {
                    key,
                    node: (inner.render)(item),
                }
            })
            .collect();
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
        ForState { inner }
    }

    fn build(&self, props: &Self::Props, state: &Self::State) -> ComponentNode {
        let inner = lock(&state.inner);
        self.rows_node(&inner)
            .with_updater(Arc::new(ForUpdater {
                inner: Arc::clone(&state.inner),
            }))
            .with_props(props_props(props))
    }

    fn mount(&self, props: &Self::Props) -> ComponentMount<Self::State> {
        let state = ComponentBuilder::create_state(self, props);
        let mut inner = lock(&state.inner);
        Self::fill_rows(&mut inner);
        drop(inner);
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
        ForUpdater {
            inner: Arc::clone(&state.inner),
        }
        .update(&mut node, assignment)
    }

    fn root(&self, state: &Self::State) -> Option<ComponentNode> {
        Some(self.rows_node(&lock(&state.inner)))
    }
}

/// The props of the container node. The container carries no properties of its own.
fn props_props(_props: &ForBuilder) -> Value {
    Value::Object(serde_json::Map::new())
}
