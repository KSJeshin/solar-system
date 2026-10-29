use bevy::math::{DQuat, DVec3};

use crate::astronomy::time::SimTime;

/// Identifies a celestial body in V1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyId {
    Sun,
    Earth,
    Moon,
}

/// Computed state of a single body at a given simulation time.
#[derive(Debug, Clone)]
pub struct BodyState {
    pub id: BodyId,
    /// Position in the ecliptic J2000.0 frame, centred on the Sun, in metres.
    pub position_m: DVec3,
    /// Orientation quaternion: transforms vectors from body-fixed frame to ecliptic frame.
    pub orientation: DQuat,
}

/// Complete simulation state at a given time, produced by any AstronomyModel implementation.
/// Rendering, cameras, overlays and UI all read from this — never from model internals.
#[derive(Debug, Clone)]
pub struct SimulationState {
    pub time: SimTime,
    pub sun: BodyState,
    pub earth: BodyState,
    pub moon: BodyState,
    /// Moon longitude of ascending node Ω(t) in radians (ecliptic J2000 frame).
    /// Regresses ~18.6-year cycle; time-varying in Realistic model.
    pub moon_omega_rad: f64,
    /// Moon argument of perigee ω(t) in radians (ecliptic J2000 frame).
    /// Precesses ~8.85-year cycle; time-varying in Realistic model.
    pub moon_arg_periapsis_rad: f64,
    /// Earth-Moon Barycentre (EMB) position in the ecliptic J2000.0 frame, metres.
    /// Lies in the ecliptic plane (z = 0) at all times — it follows the smooth
    /// Keplerian ellipse that "Earth's orbit" describes.  Earth's geometric centre
    /// and the Moon's centre are offset from this point by mu*rho and (1-mu)*rho.
    pub emb_position_m: DVec3,
}

impl SimulationState {
    pub fn body(&self, id: BodyId) -> &BodyState {
        match id {
            BodyId::Sun => &self.sun,
            BodyId::Earth => &self.earth,
            BodyId::Moon => &self.moon,
        }
    }
}

/// Trait satisfied by both the Learning (circular) and Realistic (Keplerian) models.
/// Takes a time and returns the full simulation state deterministically.
pub trait AstronomyModel: Send + Sync {
    fn evaluate(&self, time: SimTime) -> SimulationState;
}
