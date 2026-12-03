use std::io;

use sdui::{Application, BoxError};

use crate::{basic::v1, state::TodoApp};

/// Builds the Todo application from its Rust-defined view commands.
pub fn application() -> Application<TodoApp> {
    Application::new(v1::CATALOG_ID, TodoApp::default(), TodoApp::view)
}

/// Exports the checked-in command catalog from the Todo view definitions.
///
/// # Errors
///
/// Returns an error when collection fails, the view exports an unexpected number
/// of catalogs, or JSON serialization fails.
pub fn catalog_json() -> Result<String, BoxError> {
    let catalogs = application().export_catalogs()?;
    if catalogs.len() != 1 {
        return Err(io::Error::other(format!(
            "Todo must export one command catalog, got {}",
            catalogs.len()
        ))
        .into());
    }
    let mut json = serde_json::to_string_pretty(&catalogs[0])?;
    json.push('\n');
    Ok(json)
}
