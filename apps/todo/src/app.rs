use sdui::{Application, function::CatalogSet};

use crate::basic::{todo, v1};
use crate::state::TodoApp;

/// Builds the Todo application and registers its catalog commands.
///
/// # Panics
///
/// Panics if the checked-in catalog is invalid or command registration fails.
pub fn application() -> Application<TodoApp> {
    let catalogs = CatalogSet::from_json(include_str!("../catalog.json"))
        .expect("the Todo command catalog must be valid");
    let mut application =
        Application::new(v1::CATALOG_ID, TodoApp::default(), TodoApp::view).with_catalogs(catalogs);
    todo::functions::AddTodoFunction::register(&mut application, |state, args| {
        state.add_title(&args.title)
    })
    .expect("addTodo registration must match its catalog declaration");
    application
}
