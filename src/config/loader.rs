use std::path::Path;

use serde::de::DeserializeOwned;

use crate::config::error::ConfigError;
use crate::config::schema::SchemaVersion;

pub fn load_toml<T: DeserializeOwned>(path: &Path) -> Result<T, ConfigError> {
    let content = std::fs::read_to_string(path)
        .map_err(|source| ConfigError::Io { path: path.to_path_buf(), source })?;
    toml::from_str(&content)
        .map_err(|source| ConfigError::TomlParse { path: path.to_path_buf(), source })
}

pub fn load_json<T: DeserializeOwned>(path: &Path) -> Result<T, ConfigError> {
    let content = std::fs::read_to_string(path)
        .map_err(|source| ConfigError::Io { path: path.to_path_buf(), source })?;
    serde_json::from_str(&content)
        .map_err(|source| ConfigError::JsonParse { path: path.to_path_buf(), source })
}

/// Parses the file twice: first to check schema_version, then to deserialise T.
/// Returns UnsupportedVersion if the version field does not match expected_version.
pub fn load_versioned_toml<T: DeserializeOwned>(
    path: &Path,
    expected_version: u32,
) -> Result<T, ConfigError> {
    let content = std::fs::read_to_string(path)
        .map_err(|source| ConfigError::Io { path: path.to_path_buf(), source })?;

    let version: SchemaVersion = toml::from_str(&content)
        .map_err(|source| ConfigError::TomlParse { path: path.to_path_buf(), source })?;

    if version.schema_version != expected_version {
        return Err(ConfigError::UnsupportedVersion {
            path: path.to_path_buf(),
            found: version.schema_version,
            expected: expected_version,
        });
    }

    toml::from_str(&content)
        .map_err(|source| ConfigError::TomlParse { path: path.to_path_buf(), source })
}
