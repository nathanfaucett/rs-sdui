//! Core reactive primitives for signal-driven UI.

pub mod builder;
pub mod children;
pub mod component;
pub mod control;
pub mod dynamic;
pub mod function;
pub mod macros;
pub mod platform;
pub mod renderer;
pub mod signal;
pub mod template;
pub mod test_utils;
pub mod transport;

pub use a2ui::DataPath;
pub use builder::{
    ComponentBuilder, ComponentMessage, ComponentNode, ComponentNodeData, FunctionCall,
    FunctionResult, IdAssignment, NamedAssignment, NamedChild, NamedChildData, NodeUpdate,
    PendingChild, PendingSlot, ReactiveBinding, RenderError, RenderId, RenderInput, RenderOutput,
};
pub use children::{Child, IntoChild, IntoChildren, NamedEntry};
pub use component::{
    CallFuture, ComponentInstance, ComponentState, FunctionExecutor, InstanceError, PathResolver,
    ReactiveInstance, RegistryExecutor,
};
pub use control::{ForBuilder, ForState, IntoBranch, ShowBuilder, ShowState, child_template};
pub use dynamic::{
    Bind, Bound, Dynamic, DynamicBoolean, DynamicNumber, DynamicString, DynamicStringList,
    DynamicValue,
};
pub use function::{FunctionContext, FunctionHandler, FunctionRegistration, FunctionRegistry};
pub use macros::{component, function};
pub use platform::{MaybeSend, MaybeSync};
pub use renderer::{CollectingRenderer, NoopRenderer, Renderer};
pub use signal::{
    Derived, EffectHandle, ErasedReactive, Reactive, ReadSignal, Signal, effect, flush_microtasks,
};
pub use template::{
    ChildFuture, ChildTemplate, ComponentMount, Template, resolve_templates, template,
};
#[cfg(not(target_arch = "wasm32"))]
pub use transport::WsTransport;
pub use transport::{
    InMemoryTransport, NoopTransport, Transport, TransportControl, TransportError, TransportMessage,
};
