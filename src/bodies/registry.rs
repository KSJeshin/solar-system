use std::collections::HashMap;
use std::path::Path;

use crate::bodies::body::BodyConfig;
use crate::config::{load_versioned_toml, ConfigError, BODY_SCHEMA_VERSION};

/// Holds all loaded body configurations, keyed by body name.
#[derive(Debug, Default)]
pub struct BodyRegistry {
    bodies: HashMap<String, BodyConfig>,
}

impl BodyRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Load a body from a TOML file and add it to the registry.
    /// Returns Err if the file is invalid, has the wrong schema version, or if the parent
    /// body named in the config has not been loaded yet (hierarchy check).
    pub fn load_body(&mut self, path: &Path) -> Result<(), ConfigError> {
        let config: BodyConfig = load_versioned_toml(path, BODY_SCHEMA_VERSION)?;
        validate_body(&config, path, &self.bodies)?;
        self.bodies.insert(config.body.name.clone(), config);
        Ok(())
    }

    /// Load Sun, Earth and Moon from the given data directory.
    /// Caller is responsible for resolving the path; see Phase 16 packaging notes in persistence/mod.rs.
    pub fn load_default_bodies(data_dir: &Path) -> Result<Self, ConfigError> {
        let mut reg = Self::new();
        // Load in hierarchy order: parent before child.
        reg.load_body(&data_dir.join("sun.toml"))?;
        reg.load_body(&data_dir.join("earth.toml"))?;
        reg.load_body(&data_dir.join("moon.toml"))?;
        Ok(reg)
    }

    pub fn get(&self, name: &str) -> Option<&BodyConfig> {
        self.bodies.get(name)
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.bodies.keys().map(|s| s.as_str())
    }
}

fn validate_body(
    config: &BodyConfig,
    path: &Path,
    existing: &HashMap<String, BodyConfig>,
) -> Result<(), ConfigError> {
    use crate::config::ConfigError::*;

    // Name must be non-empty.
    if config.body.name.trim().is_empty() {
        return Err(MissingField { field: "body.name".into(), path: path.to_path_buf() });
    }

    // If a parent is specified it must already be in the registry.
    if let Some(parent) = &config.body.parent {
        if !existing.contains_key(parent.as_str()) {
            return Err(InvalidValue {
                field: "body.parent".into(),
                path: path.to_path_buf(),
                reason: format!("parent '{parent}' has not been loaded yet"),
            });
        }
    }

    // Physical values must be positive.
    let p = path;
    if config.physical.mean_radius.value <= 0.0 {
        return Err(InvalidValue {
            field: "physical.mean_radius.value".into(),
            path: p.to_path_buf(),
            reason: "must be positive".into(),
        });
    }
    if config.physical.mass.value <= 0.0 {
        return Err(InvalidValue {
            field: "physical.mass.value".into(),
            path: p.to_path_buf(),
            reason: "must be positive".into(),
        });
    }

    // Orbital data: if present, period and semi-major axis must be positive.
    if let Some(orb) = &config.orbital {
        if orb.period_sidereal_s.value <= 0.0 {
            return Err(InvalidValue {
                field: "orbital.period_sidereal_s.value".into(),
                path: p.to_path_buf(),
                reason: "must be positive".into(),
            });
        }
        if orb.semi_major_axis_m.value <= 0.0 {
            return Err(InvalidValue {
                field: "orbital.semi_major_axis_m.value".into(),
                path: p.to_path_buf(),
                reason: "must be positive".into(),
            });
        }
    }

    Ok(())
}
