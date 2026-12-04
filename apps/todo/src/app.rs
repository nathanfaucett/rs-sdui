use sdui::Application;

use crate::{basic::v1, state::TodoApp};

/// Builds the Todo application from its Rust-defined view commands.
pub fn application() -> Application<TodoApp> {
    Application::new(v1::CATALOG_ID, TodoApp::default(), TodoApp::view)
}
