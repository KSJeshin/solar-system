use crate::astronomy::time::SimTime;

/// Orbital elements for a circular orbit used by the Learning Model.
#[derive(Debug, Clone)]
pub struct CircularElements {
    /// Orbital radius (metres).
    pub radius_m: f64,
    /// Orbital period (seconds).
    pub period_s: f64,
    /// Longitude of ascending node (radians, in ecliptic plane).
    pub omega_rad: f64,
    /// Inclination to ecliptic (radians).
    pub inclination_rad: f64,
    /// Initial angle in the orbital plane at the reference epoch (radians from ascending node).
    pub theta0_rad: f64,
    /// Reference epoch for theta0.
    pub epoch: SimTime,
}

/// Orbital elements for a Keplerian (elliptical) orbit — used by the Realistic Model (Phase 5).
#[derive(Debug, Clone)]
pub struct KeplerianElements {
    /// Semi-major axis (metres).
    pub semi_major_axis_m: f64,
    /// Orbital eccentricity (dimensionless).
    pub eccentricity: f64,
    /// Inclination to ecliptic (radians).
    pub inclination_rad: f64,
    /// Longitude of ascending node (radians).
    pub omega_rad: f64,
    /// Argument of periapsis (radians).
    pub arg_periapsis_rad: f64,
    /// Mean anomaly at epoch (radians).
    pub mean_anomaly0_rad: f64,
    /// Reference epoch.
    pub epoch: SimTime,
    /// Orbital period (seconds).
    pub period_s: f64,
}
