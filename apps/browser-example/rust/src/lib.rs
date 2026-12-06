mod application;
mod browser;
#[cfg(not(target_arch = "wasm32"))]
pub mod server;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use browser::{BrowserApp, BrowserInstance, browser_application};
#[cfg(target_arch = "wasm32")]
pub use wasm::*;
