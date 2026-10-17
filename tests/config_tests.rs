use serde::Deserialize;
use solar_system::config::{self, ConfigError};
use solar_system::config::validation::require_positive_f64;

#[derive(Deserialize, Debug)]
struct TestConfig {
    schema_version: u32,
    name: String,
    value: f64,
}

fn fixture(name: &str) -> std::path::PathBuf {
    std::path::Path::new("tests/fixtures/config").join(name)
}

#[test]
fn loads_valid_toml() {
    let cfg: TestConfig = config::load_toml(&fixture("valid.toml")).unwrap();
    assert_eq!(cfg.schema_version, 1);
    assert_eq!(cfg.name, "test");
    assert_eq!(cfg.value, 42.0);
}

#[test]
fn rejects_wrong_schema_version() {
    let err = config::load_versioned_toml::<TestConfig>(&fixture("wrong_version.toml"), 1)
        .unwrap_err();
    assert!(
        matches!(err, ConfigError::UnsupportedVersion { found: 99, expected: 1, .. }),
        "unexpected error: {err}"
    );
}

#[test]
fn rejects_malformed_toml() {
    let err = config::load_toml::<TestConfig>(&fixture("malformed.toml")).unwrap_err();
    assert!(
        matches!(err, ConfigError::TomlParse { .. }),
        "unexpected error: {err}"
    );
}

#[test]
fn rejects_missing_required_field() {
    // serde reports missing fields as a TOML parse/deserialise error
    let err = config::load_toml::<TestConfig>(&fixture("missing_field.toml")).unwrap_err();
    assert!(
        matches!(err, ConfigError::TomlParse { .. }),
        "unexpected error: {err}"
    );
}

#[test]
fn loads_negative_value_from_toml() {
    // Loading succeeds; negative-value rejection is a post-parse validation step
    let cfg: TestConfig = config::load_toml(&fixture("negative_value.toml")).unwrap();
    assert_eq!(cfg.value, -5.0);
}

#[test]
fn validation_rejects_negative_value() {
    let path = fixture("negative_value.toml");
    let cfg: TestConfig = config::load_toml(&path).unwrap();
    let err = require_positive_f64(cfg.value, "value", &path).unwrap_err();
    assert!(
        matches!(err, ConfigError::InvalidValue { .. }),
        "unexpected error: {err}"
    );
}
