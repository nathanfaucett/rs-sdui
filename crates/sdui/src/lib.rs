//! Server-driven UI applications and transport-independent authoring for A2UI v1.0.
//!
//! Rendering, transport, and renderer-side expression evaluation stay outside
//! this crate. Function validation and RPC are available through `function`.

mod app;
#[cfg(feature = "function")]
pub mod function;
mod state;
mod view;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use app::{
    APPLICATION_HOST_CATALOG_ID,
    application::{Application, MountedApplication},
    error::ApplicationError,
    remote::RemoteApplication,
};
pub use sdui_derive::{A2uiData, Command, CommandValue};
pub use state::{A2uiData, CollectionPath, FormatTemplate, StatePath, StateSlot, ViewScope};
#[cfg(feature = "function")]
pub use view::command::{
    CatalogDefinition, Command, CommandCall, CommandHandler, CommandRegistration, CommandValue,
};
pub use view::{
    action::{Action, ActionResult, BoxError, IntoActionResult},
    effect::Effect,
    element::{Children, Element, IntoChildren, SurfaceExt, Template},
    platform::{MaybeSend, MaybeSync},
};
#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
pub use wasm::local::WasmApplication;
