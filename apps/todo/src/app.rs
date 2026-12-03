use sdui::{Application, function::CatalogSet};

use crate::basic::{todo, v1};
use crate::state::{Filter, TodoApp};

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
    register_commands(&mut application);
    application
}

/// Registers every Todo command on an application with the Todo catalog.
///
/// # Panics
///
/// Panics if a registration does not match its checked-in catalog declaration.
pub fn register_commands(application: &mut Application<TodoApp>) {
    todo::functions::AddTodoFunction::register(application, |state, args| {
        state.add_title(&args.title)
    })
    .expect("addTodo registration must match its catalog declaration");
    todo::functions::RenameTodoFunction::register(application, |state, args| {
        state.rename(todo_id(args.id)?, &args.title)
    })
    .expect("renameTodo registration must match its catalog declaration");
    todo::functions::ToggleTodoFunction::register(application, |state, args| {
        state.toggle(todo_id(args.id)?)
    })
    .expect("toggleTodo registration must match its catalog declaration");
    todo::functions::DeleteTodoFunction::register(application, |state, args| {
        state.remove(todo_id(args.id)?)
    })
    .expect("deleteTodo registration must match its catalog declaration");
    todo::functions::SetFilterFunction::register(application, |state, args| {
        state.with_filter(match args.filter {
            todo::functions::SetFilterFilter::All => Filter::all(),
            todo::functions::SetFilterFilter::Active => Filter::active(),
            todo::functions::SetFilterFilter::Completed => Filter::completed(),
        })
    })
    .expect("setFilter registration must match its catalog declaration");
    todo::functions::ClearCompletedFunction::register(application, |state, _args| {
        state.clear_completed()
    })
    .expect("clearCompleted registration must match its catalog declaration");
}

fn todo_id(id: f64) -> Result<u64, sdui::BoxError> {
    if id.is_finite() && id >= 0.0 && id.fract() == 0.0 && id < 18_446_744_073_709_551_616.0 {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the range and integrality checks make this conversion exact"
        )]
        Ok(id as u64)
    } else {
        Err("a todo command needs an unsigned integer id".into())
    }
}
