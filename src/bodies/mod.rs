pub mod body;
pub mod registry;

pub use body::{BodyConfig, BodyMeta, Measured, OrbitalData, PhysicalData, RotationalData};
pub use registry::BodyRegistry;

use bevy::prelude::*;

pub struct BodiesPlugin;

impl Plugin for BodiesPlugin {
    fn build(&self, _app: &mut App) {
        // Body loading wired up in Phase 2 via a startup system.
    }
}
