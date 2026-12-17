//! Template types for async component setup and nested child components.

use crate::builder::{ComponentBuilder, ComponentNode, PendingSlot};
use crate::signal::{ErasedReactive, Reactive};
use std::fmt;
use std::mem;
use std::pin::Pin;
use std::sync::Arc;

/// A template is an async computation that produces a `ComponentNode`.
/// Runs once per component instance at mount time.
pub type Template<R = ErasedReactive> = Pin<Box<dyn Future<Output = ComponentNode<R>> + Send>>;

/// Async component setup returning the state and tree used for later updates.
pub type ComponentMount<S> = Pin<Box<dyn Future<Output = (S, ComponentNode)> + Send>>;

/// The boxed future produced by a child template.
pub type ChildFuture = Pin<Box<dyn Future<Output = ComponentNode> + Send>>;

/// A nested component mounted as a child of another component.
///
/// The template holds a thunk so the child future can be created for each
/// mount. Cloning a template shares the same component construction.
#[derive(Clone)]
pub struct ChildTemplate {
    build: Arc<dyn Fn() -> ChildFuture + Send + Sync>,
}

impl ChildTemplate {
    /// Create a child template from a factory that builds a fresh child future.
    pub fn new<F, Fut>(factory: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ComponentNode> + Send + 'static,
    {
        Self {
            build: Arc::new(move || Box::pin(factory())),
        }
    }

    /// Create a child template from a component builder and its props.
    pub fn from_builder<B>(builder: B, props: B::Props) -> Self
    where
        B: ComponentBuilder + Clone + Send + Sync + 'static,
        B::Props: Send + 'static,
    {
        Self::new(move || {
            let builder = builder.clone();
            let props = props.clone();
            async move { builder.mount(&props).await.1 }
        })
    }

    /// Create the child future for one mount.
    pub fn future(&self) -> ChildFuture {
        (self.build)()
    }
}

impl fmt::Debug for ChildTemplate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChildTemplate").finish_non_exhaustive()
    }
}

/// Helper to create a template from a future.
pub fn template<R, F>(future: F) -> Template<R>
where
    R: Reactive,
    F: Future<Output = ComponentNode<R>> + Send + 'static,
{
    Box::pin(future)
}

/// Await every pending child template and splice the resolved nodes into the tree.
pub async fn resolve_templates(mut node: ComponentNode) -> ComponentNode {
    for pending in mem::take(&mut node.pending) {
        let resolved = Box::pin(resolve_templates(pending.template.future().await)).await;
        match pending.slot {
            PendingSlot::Position(index) => node.children[index] = resolved,
            PendingSlot::Named(index) => node.named[index].node = resolved,
        }
    }
    let mut children = Vec::with_capacity(node.children.len());
    for child in node.children {
        children.push(Box::pin(resolve_templates(child)).await);
    }
    node.children = children;
    for named in &mut node.named {
        let node = mem::replace(&mut named.node, ComponentNode::new("Pending"));
        named.node = Box::pin(resolve_templates(node)).await;
    }
    node
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builder::ReactiveBinding;
    use crate::signal::Signal;
    use futures::executor::block_on;

    #[test]
    fn template_creation() {
        let t = template(async { ComponentNode::<Signal<serde_json::Value>>::new("Test") });

        // Template is a pinned boxed future
        drop(t);
    }

    #[test]
    fn template_execution() {
        let node = block_on(template(async {
            ComponentNode::<Signal<serde_json::Value>>::new("AsyncComponent")
                .with_props(serde_json::json!({"value": 42}))
        }));

        assert_eq!(node.component_type, "AsyncComponent");
        assert_eq!(node.props, serde_json::json!({"value": 42}));
    }

    #[test]
    fn template_with_signals() {
        let signal = Signal::new(100);
        let node = block_on(template(async move {
            ComponentNode::new("Counter").with_binding(ReactiveBinding::new("count", signal))
        }));

        assert_eq!(node.component_type, "Counter");
        assert_eq!(node.reactive_bindings.len(), 1);
        assert_eq!(node.reactive_bindings[0].path, "count");
        assert_eq!(
            node.reactive_bindings[0].source.to_value(),
            serde_json::json!(100)
        );
    }

    #[test]
    fn child_template_resolves_into_the_parent_tree() {
        let node = ComponentNode::new("Column").with_child_template(ChildTemplate::new(|| async {
            ComponentNode::new("Text").with_props(serde_json::json!({"value": "child"}))
        }));

        let resolved = block_on(resolve_templates(node));

        assert_eq!(resolved.children.len(), 1);
        assert_eq!(resolved.children[0].component_type, "Text");
        assert!(resolved.pending.is_empty());
    }
}
