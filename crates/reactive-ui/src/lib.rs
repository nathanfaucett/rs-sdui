//! Core reactive primitives for signal-driven UI.

pub mod builder;
pub mod component;
pub mod function;
pub mod macros;
pub mod renderer;
pub mod signal;
pub mod template;
pub mod test_utils;
pub mod transport;

pub use builder::{
    ComponentBuilder, ComponentMessage, ComponentNode, ComponentNodeData, FunctionCall,
    FunctionResult, IdAssignment, ReactiveBinding, RenderError, RenderId, RenderInput,
    RenderOutput,
};
pub use component::{ComponentInstance, ComponentState, InstanceError, ReactiveInstance};
pub use function::{FunctionContext, FunctionHandler, FunctionRegistration, FunctionRegistry};
pub use macros::{component, function};
pub use renderer::{CollectingRenderer, NoopRenderer, Renderer};
pub use signal::{
    Derived, EffectHandle, ErasedReactive, Reactive, ReadSignal, Signal, effect, flush_microtasks,
};
pub use template::{ComponentMount, Template, template};
pub use transport::{
    InMemoryTransport, Transport, TransportControl, TransportError, TransportMessage,
};
