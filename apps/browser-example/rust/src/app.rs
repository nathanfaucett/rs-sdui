use sdui::Application;

use crate::basic::v1;
use crate::state::TodoApp;

pub const SURFACE_ID: &str = "main";

pub fn application() -> Application<TodoApp> {
    Application::new(v1::CATALOG_ID, TodoApp::default(), TodoApp::view)
}
