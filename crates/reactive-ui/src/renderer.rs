//! Renderer trait and associated types.

use crate::builder::{
    ComponentMessage, ComponentNode, IdAssignment, RenderError, RenderInput, RenderOutput,
};
use crate::platform::{MaybeSend, MaybeSync};
use crate::signal::Reactive;
use std::fmt::Debug;
use std::marker::PhantomData;
use std::sync::Mutex;

/// Pure renderer trait: `render(input) -> Result<output, Error>`.
///
/// The renderer is a pure function that translates `ComponentMessage`s into
/// platform-specific messages (e.g., A2UI `UpdateComponents`, DOM mutations).
/// It does not own state or transport — those are managed externally.
pub trait Renderer<R: Reactive>: MaybeSend + MaybeSync {
    /// Standard message type produced by this renderer.
    type Message: Clone + Debug + Send + Sync;

    /// The mounted surface ID, when the renderer has one.
    ///
    /// Instances reject function calls addressed to a different surface.
    fn surface_id(&self) -> Option<&str> {
        None
    }

    /// Process a render input and produce output.
    ///
    /// This is a pure function: given the same input, it should produce the same output.
    /// The renderer translates component messages to host messages and updates the ID assignment.
    ///
    /// # Errors
    ///
    /// Returns an error when the input cannot be translated by the renderer.
    fn render(&self, input: RenderInput) -> Result<RenderOutput<Self::Message>, RenderError>;

    /// Build mount or recovery output without re-evaluating the component template.
    ///
    /// # Errors
    ///
    /// Returns an error when the tree cannot be translated by the renderer.
    fn snapshot(
        &self,
        root: &ComponentNode<R>,
        assignment: IdAssignment,
    ) -> Result<RenderOutput<Self::Message>, RenderError>;
}

/// Blanket implementation for boxed renderers.
impl<R, M> Renderer<R> for Box<dyn Renderer<R, Message = M>>
where
    R: Reactive,
    M: Clone + Debug + Send + Sync,
{
    type Message = M;

    fn render(&self, input: RenderInput) -> Result<RenderOutput<M>, RenderError> {
        self.as_ref().render(input)
    }

    fn snapshot(
        &self,
        root: &ComponentNode<R>,
        assignment: IdAssignment,
    ) -> Result<RenderOutput<M>, RenderError> {
        self.as_ref().snapshot(root, assignment)
    }
}

/// Blanket implementation for reference renderers.
impl<R: Reactive, T: Renderer<R> + ?Sized> Renderer<R> for &T {
    type Message = T::Message;

    fn render(&self, input: RenderInput) -> Result<RenderOutput<Self::Message>, RenderError> {
        (*self).render(input)
    }

    fn snapshot(
        &self,
        root: &ComponentNode<R>,
        assignment: IdAssignment,
    ) -> Result<RenderOutput<Self::Message>, RenderError> {
        (*self).snapshot(root, assignment)
    }
}

/// A no-op renderer for testing that just passes messages through.
#[derive(Debug)]
pub struct NoopRenderer<R: Reactive> {
    _phantom: PhantomData<R>,
}

impl<R: Reactive> NoopRenderer<R> {
    /// Create a new no-op renderer.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            _phantom: PhantomData,
        }
    }
}

impl<R: Reactive> Default for NoopRenderer<R> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: Reactive> Renderer<R> for NoopRenderer<R> {
    type Message = ComponentMessage;

    fn render(&self, input: RenderInput) -> Result<RenderOutput<Self::Message>, RenderError> {
        Ok(RenderOutput::new(input.messages, input.assignment))
    }

    fn snapshot(
        &self,
        _root: &ComponentNode<R>,
        assignment: IdAssignment,
    ) -> Result<RenderOutput<Self::Message>, RenderError> {
        Ok(RenderOutput::new(Vec::new(), assignment))
    }
}

/// A renderer that collects all messages for inspection (testing).
#[derive(Debug)]
pub struct CollectingRenderer<R: Reactive> {
    messages: Mutex<Vec<ComponentMessage>>,
    _phantom: PhantomData<R>,
}

impl<R: Reactive> CollectingRenderer<R> {
    /// Create a new collecting renderer.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            messages: Mutex::new(Vec::new()),
            _phantom: PhantomData,
        }
    }

    /// Get all collected messages.
    ///
    /// # Panics
    ///
    /// Panics if the message lock is poisoned.
    pub fn messages(&self) -> Vec<ComponentMessage> {
        self.messages.lock().unwrap().clone()
    }

    /// Clear collected messages.
    ///
    /// # Panics
    ///
    /// Panics if the message lock is poisoned.
    pub fn clear(&self) {
        self.messages.lock().unwrap().clear();
    }
}

impl<R: Reactive> Default for CollectingRenderer<R> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: Reactive> Renderer<R> for CollectingRenderer<R> {
    type Message = ComponentMessage;

    fn render(&self, input: RenderInput) -> Result<RenderOutput<Self::Message>, RenderError> {
        self.messages.lock().unwrap().extend(input.messages.clone());
        Ok(RenderOutput::new(input.messages, input.assignment))
    }

    fn snapshot(
        &self,
        _root: &ComponentNode<R>,
        assignment: IdAssignment,
    ) -> Result<RenderOutput<Self::Message>, RenderError> {
        Ok(RenderOutput::new(Vec::new(), assignment))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builder::{FunctionCall, RenderId};
    use crate::signal::Signal;
    use serde_json::json;

    #[test]
    fn noop_renderer_passes_through() {
        let renderer = NoopRenderer::<Signal<serde_json::Value>>::new();
        let assignment = IdAssignment::new_root(RenderId::new(1));
        let messages = vec![ComponentMessage::UpdateProps {
            component_id: RenderId::new(1),
            props: json!({"a": 1}),
        }];
        let input = RenderInput::new(messages.clone(), assignment);
        let output = renderer.render(input).unwrap();

        assert_eq!(output.messages, messages);
        assert_eq!(output.assignment.render_id, RenderId::new(1));
    }

    #[test]
    fn collecting_renderer_collects() {
        let renderer = CollectingRenderer::<Signal<serde_json::Value>>::new();
        let assignment = IdAssignment::new_root(RenderId::new(1));
        let messages = vec![
            ComponentMessage::UpdateData {
                path: "test".to_string(),
                value: json!(42),
            },
            ComponentMessage::CallFunction {
                correlation_id: "1".to_string(),
                call: FunctionCall {
                    name: "fn".to_string(),
                    catalog_id: None,
                    args: json!({}),
                },
            },
        ];
        let input = RenderInput::new(messages.clone(), assignment);
        let _output = renderer.render(input).unwrap();

        let collected = renderer.messages();
        assert_eq!(collected.len(), 2);
        assert_eq!(collected[0], messages[0]);
        assert_eq!(collected[1], messages[1]);
    }

    #[test]
    fn collecting_renderer_clear() {
        let renderer = CollectingRenderer::<Signal<serde_json::Value>>::new();
        let assignment = IdAssignment::new_root(RenderId::new(1));
        let messages = vec![ComponentMessage::UpdateData {
            path: "test".to_string(),
            value: json!(1),
        }];
        let input = RenderInput::new(messages, assignment);
        let _ = renderer.render(input).unwrap();

        assert_eq!(renderer.messages().len(), 1);
        renderer.clear();
        assert_eq!(renderer.messages().len(), 0);
    }

    #[test]
    fn boxed_renderer_works() {
        let renderer: Box<dyn Renderer<Signal<serde_json::Value>, Message = ComponentMessage>> =
            Box::new(NoopRenderer::new());
        let assignment = IdAssignment::new_root(RenderId::new(1));
        let input = RenderInput::new(vec![], assignment);
        let output = renderer.render(input).unwrap();
        assert_eq!(output.messages.len(), 0);
    }

    #[test]
    fn ref_renderer_works() {
        let renderer = NoopRenderer::<Signal<serde_json::Value>>::new();
        let ref_renderer: &dyn Renderer<Signal<serde_json::Value>, Message = ComponentMessage> =
            &renderer;
        let assignment = IdAssignment::new_root(RenderId::new(1));
        let input = RenderInput::new(vec![], assignment);
        let output = ref_renderer.render(input).unwrap();
        assert_eq!(output.messages.len(), 0);
    }
}
