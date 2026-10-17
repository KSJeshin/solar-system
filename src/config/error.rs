use std::path::PathBuf;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Failed to read '{path}': {source}")]
    Io { path: PathBuf, source: std::io::Error },

    #[error("Failed to parse TOML in '{path}': {source}")]
    TomlParse {
        path: PathBuf,
        source: toml::de::Error,
    },

    #[error("Failed to parse JSON in '{path}': {source}")]
    JsonParse {
        path: PathBuf,
        source: serde_json::Error,
    },

    #[error("Unsupported schema version {found} in '{path}', expected {expected}")]
    UnsupportedVersion {
        path: PathBuf,
        found: u32,
        expected: u32,
    },

    #[error("Missing required field '{field}' in '{path}'")]
    MissingField { field: String, path: PathBuf },

    #[error("Invalid value for '{field}' in '{path}': {reason}")]
    InvalidValue {
        field: String,
        path: PathBuf,
        reason: String,
    },

    #[error("Duplicate entry '{key}' in '{path}'")]
    Duplicate { key: String, path: PathBuf },
}
