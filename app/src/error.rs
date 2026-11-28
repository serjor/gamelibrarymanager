//! One error type towards the interface. The messages are made to be read on
//! the screen, not to debug.
//!
//! The messages of this crate come from the catalogue, in the active
//! language. An error of a different crate (`crates/*`) is forwarded as it
//! comes: it is technical text of a different layer.

use std::fmt;

use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// A message that is already in words for the screen.
    Message(String),
    MissingCredential,
    Storage(#[from] storage::StorageError),
    Secrets(#[from] secrets::SecretsError),
    Connector(#[from] domain::ConnectorError),
    Metadata(#[from] metadata::MetadataError),
    MissingIgdbCredentials,
    MissingItadCredentials,
    Serde(#[from] serde_json::Error),
    Busy,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Message(message) => f.write_str(message),
            Self::MissingCredential => f.write_str(&t!("error-missing-credential")),
            Self::Storage(error) => fmt::Display::fmt(error, f),
            Self::Secrets(error) => fmt::Display::fmt(error, f),
            Self::Connector(error) => fmt::Display::fmt(error, f),
            Self::Metadata(error) => fmt::Display::fmt(error, f),
            Self::MissingIgdbCredentials => f.write_str(&t!("error-missing-igdb")),
            Self::MissingItadCredentials => f.write_str(&t!("error-missing-itad")),
            Self::Serde(error) => {
                f.write_str(&t!("error-unreadable-data", error = error.to_string()))
            }
            Self::Busy => f.write_str(&t!("error-busy")),
        }
    }
}

// A report that is written out carries the error as its message and nothing
// else: an error is not a place to show internal state.
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
