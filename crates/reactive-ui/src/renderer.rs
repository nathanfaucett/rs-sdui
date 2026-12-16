//! Renderer trait and associated types.

use crate::builder::{ComponentMessage, RenderError, RenderInput, RenderOutput};
use crate::signal::Reactive;
use std::marker::PhantomData;
use std::sync::Mutex;

/// Pure renderer trait: `render(input) -> Result<output, Error>`.
///
/// The renderer is a pure function that translates `ComponentMessage`s into
/// platform-specific messages (e.g., A2UI `UpdateComponents`, DOM mutations).
/// It does not own state or transport — those are managed externally.
pub trait Renderer<R: Reactive>: Send + Sync {
    /// Process a render input and produce output.
    ///
    /// This is a pure function: given the same input, it should produce the same output.
    /// The renderer translates component messages to host messages and updates the ID assignment.
    ///
    /// # Errors
    ///
    /// Returns an error when the input cannot be translated by the renderer.
    fn render(&self, input: RenderInput<R>) -> Result<RenderOutput<R>, RenderError>;
}

/// Blanket implementation for boxed renderers.
impl<R: Reactive> Renderer<R> for Box<dyn Renderer<R>> {
    fn render(&self, input: RenderInput<R>) -> Result<RenderOutput<R>, RenderError> {
        self.as_ref().render(input)
    }
}

/// Blanket implementation for reference renderers.
impl<R: Reactive, T: Renderer<R> + ?Sized> Renderer<R> for &T {
    fn render(&self, input: RenderInput<R>) -> Result<RenderOutput<R>, RenderError> {
        (*self).render(input)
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
    fn render(&self, input: RenderInput<R>) -> Result<RenderOutput<R>, RenderError> {
        Ok(RenderOutput::new(input.messages, input.assignment))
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
    fn render(&self, input: RenderInput<R>) -> Result<RenderOutput<R>, RenderError> {
        self.messages.lock().unwrap().extend(input.messages.clone());
        Ok(RenderOutput::new(input.messages, input.assignment))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builder::{FunctionCall, IdAssignment, RenderId};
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
                correlation_id: 1,
                call: FunctionCall {
                    name: "fn".to_string(),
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
        let renderer: Box<dyn Renderer<Signal<serde_json::Value>>> = Box::new(NoopRenderer::new());
        let assignment = IdAssignment::new_root(RenderId::new(1));
        let input = RenderInput::new(vec![], assignment);
        let output = renderer.render(input).unwrap();
        assert_eq!(output.messages.len(), 0);
    }

    #[test]
    fn ref_renderer_works() {
        let renderer = NoopRenderer::<Signal<serde_json::Value>>::new();
        let ref_renderer: &dyn Renderer<Signal<serde_json::Value>> = &renderer;
        let assignment = IdAssignment::new_root(RenderId::new(1));
        let input = RenderInput::new(vec![], assignment);
        let output = ref_renderer.render(input).unwrap();
        assert_eq!(output.messages.len(), 0);
    }
}
