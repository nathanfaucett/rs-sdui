//! A reusable reactive todo application for native and browser WASM hosts.

mod actions;
mod app;
pub mod basic;
pub mod state;
pub mod view;
#[cfg(all(target_arch = "wasm32", feature = "wasm-export"))]
pub mod wasm;

pub use actions::TodoApp;
pub use app::{TodoInstance, TodoSignal, catalog_documents, mount};
pub use state::{Filter, Summary, Todo};
pub use view::COMMAND_CATALOG_ID;
#[cfg(all(target_arch = "wasm32", feature = "wasm-export"))]
pub use wasm::*;
