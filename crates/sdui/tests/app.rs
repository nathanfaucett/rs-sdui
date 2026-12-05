#[path = "app/application.rs"]
mod application;
#[cfg(feature = "function")]
#[path = "app/commands.rs"]
mod commands;
#[cfg(feature = "function")]
#[path = "app/dynamic_embed.rs"]
mod dynamic_embed;
#[cfg(feature = "function")]
#[path = "app/embed.rs"]
mod embed;
#[cfg(feature = "function")]
#[path = "app/functions.rs"]
mod functions;
#[path = "app/inline.rs"]
mod inline;
#[path = "app/support/mod.rs"]
mod support;
#[cfg(feature = "function")]
#[path = "app/view_commands.rs"]
mod view_commands;
