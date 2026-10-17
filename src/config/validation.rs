use std::{collections::HashSet, path::Path};

use crate::config::error::ConfigError;

pub fn require_positive_f64(value: f64, field: &str, path: &Path) -> Result<f64, ConfigError> {
    if value <= 0.0 {
        return Err(ConfigError::InvalidValue {
            field: field.to_string(),
            path: path.to_path_buf(),
            reason: format!("must be positive, got {value}"),
        });
    }
    Ok(value)
}

pub fn require_non_negative_f64(value: f64, field: &str, path: &Path) -> Result<f64, ConfigError> {
    if value < 0.0 {
        return Err(ConfigError::InvalidValue {
            field: field.to_string(),
            path: path.to_path_buf(),
            reason: format!("must be non-negative, got {value}"),
        });
    }
    Ok(value)
}

pub fn require_non_empty_str<'a>(
    value: &'a str,
    field: &str,
    path: &Path,
) -> Result<&'a str, ConfigError> {
    if value.trim().is_empty() {
        return Err(ConfigError::MissingField {
            field: field.to_string(),
            path: path.to_path_buf(),
        });
    }
    Ok(value)
}

/// Returns Duplicate if any name appears more than once.
pub fn check_no_duplicates<'a>(
    names: impl Iterator<Item = &'a str>,
    path: &Path,
) -> Result<(), ConfigError> {
    let mut seen = HashSet::new();
    for name in names {
        if !seen.insert(name) {
            return Err(ConfigError::Duplicate {
                key: name.to_string(),
                path: path.to_path_buf(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p() -> std::path::PathBuf {
        std::path::PathBuf::from("test.toml")
    }

    #[test]
    fn positive_passes() {
        assert!(require_positive_f64(1.0, "x", &p()).is_ok());
    }

    #[test]
    fn zero_fails_positive() {
        assert!(require_positive_f64(0.0, "x", &p()).is_err());
    }

    #[test]
    fn negative_fails_positive() {
        assert!(require_positive_f64(-1.0, "x", &p()).is_err());
    }

    #[test]
    fn non_negative_allows_zero() {
        assert!(require_non_negative_f64(0.0, "x", &p()).is_ok());
    }

    #[test]
    fn negative_fails_non_negative() {
        assert!(require_non_negative_f64(-0.001, "x", &p()).is_err());
    }

    #[test]
    fn empty_string_fails() {
        assert!(require_non_empty_str("", "x", &p()).is_err());
        assert!(require_non_empty_str("   ", "x", &p()).is_err());
    }

    #[test]
    fn non_empty_string_passes() {
        assert!(require_non_empty_str("hello", "x", &p()).is_ok());
    }

    #[test]
    fn duplicate_detected() {
        let names = ["sun", "earth", "earth"];
        assert!(check_no_duplicates(names.iter().copied(), &p()).is_err());
    }

    #[test]
    fn unique_names_pass() {
        let names = ["sun", "earth", "moon"];
        assert!(check_no_duplicates(names.iter().copied(), &p()).is_ok());
    }
}
