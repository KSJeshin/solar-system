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
