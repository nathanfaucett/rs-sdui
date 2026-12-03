#[path = "app/application.rs"]
mod application;
#[cfg(feature = "function")]
#[path = "app/commands.rs"]
mod commands;
#[cfg(feature = "function")]
#[path = "app/functions.rs"]
mod functions;
#[path = "app/support/mod.rs"]
mod support;
#[cfg(feature = "function")]
#[path = "app/view_commands.rs"]
mod view_commands;
