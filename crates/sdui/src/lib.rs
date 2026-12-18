//! A2UI v1.0 function declarations, validation, and RPC processing.
//!
//! The static application runtime and the authoring macros moved to
//! `reactive-ui` and `reactive-ui-macro`. See `docs/reactive-ui-migration.md`.
//! This crate keeps the protocol function contract: catalog parsing, offline
//! `FunctionCall` validation, and the renderer-to-agent message processor.

pub mod function;
