pub mod application;
#[cfg(feature = "function")]
mod command;
mod data;
pub mod embed;
pub mod error;
pub mod host;
pub mod remote;
pub mod view;

pub use host::APPLICATION_HOST_CATALOG_ID;
