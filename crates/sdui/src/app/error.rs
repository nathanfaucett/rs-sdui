use std::{error::Error, fmt};

/// An application mount, state, or view error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApplicationError {
    InvalidState(String),
    InvalidView(String),
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidState(message) => write!(f, "invalid application state: {message}"),
            Self::InvalidView(message) => write!(f, "invalid A2UI view: {message}"),
        }
    }
}

impl Error for ApplicationError {}
