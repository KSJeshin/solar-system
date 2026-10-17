use serde::Deserialize;

pub const BODY_SCHEMA_VERSION: u32 = 1;
pub const SCENARIO_SCHEMA_VERSION: u32 = 1;
pub const SAVE_STATE_SCHEMA_VERSION: u32 = 1;

/// Minimal deserialisation target used to check schema_version before full parsing.
#[derive(Deserialize, Debug)]
pub(crate) struct SchemaVersion {
    pub schema_version: u32,
}
