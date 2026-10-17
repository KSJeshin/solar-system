use bevy::math::DVec3;
use bevy::prelude::*;
use crate::astronomy::time::constants::AU_M;

/// Per-body display-radius multipliers, settable from the UI.
/// Limits: 0.2× to 2.0× to avoid overlap or invisibility.
#[derive(Resource)]
pub struct BodySizeMultipliers {
    pub sun: f32,
    pub earth: f32,
    pub moon: f32,
}

impl Default for BodySizeMultipliers {
    fn default() -> Self {
        Self { sun: 1.0, earth: 1.0, moon: 1.0 }
    }
}

pub const BODY_SIZE_MIN: f32 = 0.2;
pub const BODY_SIZE_MAX: f32 = 2.0;

#[derive(Resource)]
pub struct ScaleConfig {
    /// Display units per metre for the planetary scale (1 AU = 10 display units).
    pub display_per_m: f64,
    /// Extra multiplier applied to the Earth–Moon offset so the Moon is visible.
    pub moon_distance_factor: f64,
    pub sun_radius: f32,
    pub earth_radius: f32,
    pub moon_radius: f32,
}

impl Default for ScaleConfig {
    fn default() -> Self {
        Self {
            display_per_m: 10.0 / AU_M,
            moon_distance_factor: 40.0,
            sun_radius: 1.5,
            earth_radius: 0.25,
            moon_radius: 0.12,
        }
    }
}

impl ScaleConfig {
    /// Convert an ecliptic-frame position (metres) to Bevy world units.
    ///
    /// Coordinate mapping: ecliptic (X, Y, Z) → Bevy (X, Z, −Y)
    /// This places the ecliptic plane on Bevy's XZ horizontal plane.
    pub fn ecliptic_to_bevy(&self, pos_m: DVec3) -> Vec3 {
        let s = self.display_per_m;
        Vec3::new((pos_m.x * s) as f32, (pos_m.z * s) as f32, (-pos_m.y * s) as f32)
    }

    /// Same as `ecliptic_to_bevy` but applies an additional `factor` (used for Moon offset).
    pub fn ecliptic_offset_to_bevy(&self, offset_m: DVec3, factor: f64) -> Vec3 {
        let s = self.display_per_m * factor;
        Vec3::new((offset_m.x * s) as f32, (offset_m.z * s) as f32, (-offset_m.y * s) as f32)
    }
}
