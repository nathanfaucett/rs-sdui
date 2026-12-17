//! Control-flow components: `Show` swaps branches, `For` diffs keyed lists.
//!
//! Both are ordinary component builders. They carry no renderer or catalog
//! support: they emit the same component messages as every other component.

use crate::builder::{
    ComponentBuilder, ComponentMessage, ComponentNode, IdAssignment, NodeUpdater,
};
use crate::signal::{ErasedReactive, Reactive, ReadSignal, Signal};
use crate::template::{ChildTemplate, ComponentMount};
use serde_json::Value;
use std::fmt;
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

/// `Show` component state.
#[derive(Clone)]
pub struct ShowState {
    inner: Arc<Mutex<ShowInner>>,
}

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

fn lock(inner: &Mutex<ShowInner>) -> MutexGuard<'_, ShowInner> {
    inner.lock().unwrap_or_else(PoisonError::into_inner)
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
