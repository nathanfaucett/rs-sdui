//! Template type for async component setup.

use crate::builder::ComponentNode;
use crate::signal::{ErasedReactive, Reactive};
use std::pin::Pin;

/// A template is an async computation that produces a `ComponentNode`.
/// Runs once per component instance at mount time.
pub type Template<R = ErasedReactive> = Pin<Box<dyn Future<Output = ComponentNode<R>> + Send>>;

/// Async component setup returning the state and tree used for later updates.
pub type ComponentMount<S> = Pin<Box<dyn Future<Output = (S, ComponentNode)> + Send>>;

/// Helper to create a template from a future.
pub fn template<R, F>(future: F) -> Template<R>
where
    R: Reactive,
    F: Future<Output = ComponentNode<R>> + Send + 'static,
{
    Box::pin(future)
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
}
