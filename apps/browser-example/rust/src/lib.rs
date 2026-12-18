//! Browser and native hosts for the reactive A2UI browser shell.

mod app;
mod application;
mod browser;
#[cfg(not(target_arch = "wasm32"))]
pub mod server;
pub mod state;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use app::{ShellInstance, catalog_documents, mount};
pub use browser::{
    BrowserContext, BrowserShellBuilder, BrowserShellProps, COMMAND_CATALOG_ID, REMOTE_SURFACE_ID,
    SURFACE_ID,
};
pub use state::{BrowserApp, BrowserInstance};
#[cfg(target_arch = "wasm32")]
pub use wasm::*;
