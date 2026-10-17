use serde::Deserialize;

/// A single authoritative scientific measurement with full provenance.
#[derive(Deserialize, Debug, Clone)]
pub struct Measured {
    pub value: f64,
    pub unit: String,
    pub description: String,
    pub source: String,
    #[serde(default)]
    pub source_id: String,
    #[serde(default)]
    pub epoch: String,
    #[serde(default)]
    pub reference_frame: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct BodyMeta {
    pub name: String,
    /// Parent body name (None for the Sun).
    pub parent: Option<String>,
    pub description: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct PhysicalData {
    pub mean_radius: Measured,
    pub mass: Measured,
}

#[derive(Deserialize, Debug, Clone)]
pub struct OrbitalData {
    pub semi_major_axis_m: Measured,
    pub eccentricity: Measured,
    pub period_sidereal_s: Measured,
    pub inclination_deg: Measured,
    pub mean_longitude_deg: Measured,
    pub longitude_ascending_node_deg: Option<Measured>,
    pub argument_of_periapsis_deg: Option<Measured>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RotationalData {
    pub obliquity_deg: Measured,
    pub period_sidereal_s: Measured,
    pub initial_prime_meridian_deg: Measured,
}

/// Complete authoritative configuration for one celestial body, loaded from TOML.
#[derive(Deserialize, Debug, Clone)]
pub struct BodyConfig {
    pub schema_version: u32,
    pub body: BodyMeta,
    pub physical: PhysicalData,
    /// None for bodies with no orbital data (e.g. the Sun).
    pub orbital: Option<OrbitalData>,
    pub rotational: RotationalData,
}
