//! Core reactive primitives for signal-driven UI.

pub mod builder;
pub mod component;
pub mod renderer;
pub mod signal;
pub mod template;
pub mod test_utils;
pub mod transport;

pub use builder::{
    ComponentBuilder, ComponentMessage, ComponentNode, FunctionCall, FunctionResult, IdAssignment,
    ReactiveBinding, RenderError, RenderId, RenderInput, RenderOutput,
};
pub use component::{ComponentInstance, InstanceError, ReactiveInstance};
pub use renderer::{CollectingRenderer, NoopRenderer, Renderer};
pub use signal::{Derived, EffectHandle, Reactive, ReadSignal, Signal, effect, flush_microtasks};
pub use template::{Template, template};
pub use transport::{
    InMemoryTransport, Transport, TransportControl, TransportError, TransportMessage,
};
