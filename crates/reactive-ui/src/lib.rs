//! Core reactive primitives for signal-driven UI.

pub mod builder;
pub mod renderer;
pub mod signal;
pub mod template;

pub use builder::{
    ComponentBuilder, ComponentMessage, ComponentNode, FunctionCall, FunctionResult, IdAssignment,
    ReactiveBinding, RenderError, RenderId, RenderInput, RenderOutput,
};
pub use renderer::{CollectingRenderer, NoopRenderer, Renderer};
pub use signal::{Derived, EffectHandle, Reactive, ReadSignal, Signal, effect, flush_microtasks};
pub use template::{template, Template};
