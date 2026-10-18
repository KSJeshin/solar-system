pub mod coordinates;
pub mod eclipse;
pub mod illumination;
pub mod math;
pub mod model;
pub mod orbit;
pub mod rotation;
pub mod time;

use bevy::prelude::*;

pub struct AstronomyPlugin;

impl Plugin for AstronomyPlugin {
    fn build(&self, _app: &mut App) {
        // Systems added in Phase 2 when the ECS simulation loop is wired up.
    }
}
