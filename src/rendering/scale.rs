use bevy::math::DVec3;
use bevy::prelude::*;
use crate::astronomy::time::constants::{AU_M, EARTH_RADIUS_M, MOON_RADIUS_M, SUN_RADIUS_M};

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
        Self { sun: 0.5, earth: 1.0, moon: 1.0 }
    }
}

pub const BODY_SIZE_MIN: f32 = 0.2;
pub const BODY_SIZE_MAX: f32 = 2.0;

/// Which distance/size scale mode is active.
#[derive(Resource, Default, PartialEq, Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum DisplayScaleMode {
    #[default]
    Educational, // Moon 40× farther, bodies inflated for visibility (current default)
    True,        // Physical distances and sizes (Moon and Earth are tiny dots)
    Custom,      // User-adjustable moon distance factor
}

/// Moon-distance amplification factor used in Custom scale mode.
#[derive(Resource)]
pub struct CustomMoonDistFactor(pub f64);
impl Default for CustomMoonDistFactor { fn default() -> Self { Self(40.0) } }

#[derive(Resource)]
pub struct ScaleConfig {
    /// Display units per metre for the planetary scale (1 AU = 10 display units).
    pub display_per_m: f64,
    /// Extra multiplier applied to the Earth–Moon offset so the Moon is visible.
    pub moon_distance_factor: f64,
    pub sun_radius: f32,
    pub earth_radius: f32,
    pub moon_radius: f32,
    /// Bevy world-space offset subtracted by `ecliptic_to_bevy`.
    /// Set to the followed body's raw position each frame so that body sits at (0,0,0),
    /// keeping f32 precision optimal regardless of scale mode or zoom level.
    pub display_origin: Vec3,
}

impl Default for ScaleConfig {
    fn default() -> Self {
        Self {
            display_per_m: 10.0 / AU_M,
            moon_distance_factor: 40.0,
            sun_radius: 1.5,
            earth_radius: 0.25,
            moon_radius: 0.12,
            display_origin: Vec3::ZERO,
        }
    }
}

impl ScaleConfig {
    /// Raw ecliptic → Bevy conversion (no origin offset).
    /// Coordinate mapping: ecliptic (X, Y, Z) → Bevy (X, Z, −Y).
    pub fn ecliptic_raw(&self, pos_m: DVec3) -> Vec3 {
        let s = self.display_per_m;
        Vec3::new((pos_m.x * s) as f32, (pos_m.z * s) as f32, (-pos_m.y * s) as f32)
    }

    /// Convert an ecliptic-frame position (metres) to Bevy world units, minus `display_origin`.
    /// When a body is followed, `display_origin` equals that body's raw position so it sits at (0,0,0).
    pub fn ecliptic_to_bevy(&self, pos_m: DVec3) -> Vec3 {
        self.ecliptic_raw(pos_m) - self.display_origin
    }

    /// Convert an ecliptic-frame *offset* (metres) to Bevy units with an extra `factor`.
    /// Offsets are differences between positions — no origin subtraction needed.
    pub fn ecliptic_offset_to_bevy(&self, offset_m: DVec3, factor: f64) -> Vec3 {
        let s = self.display_per_m * factor;
        Vec3::new((offset_m.x * s) as f32, (offset_m.z * s) as f32, (-offset_m.y * s) as f32)
    }
}

/// Educational-mode body radii (display units, inflated for visibility).
pub const EDU_SUN_RADIUS:   f32 = 1.5;
pub const EDU_EARTH_RADIUS: f32 = 0.25;
pub const EDU_MOON_RADIUS:  f32 = 0.12;

/// Compute the physical (true-scale) body radius in Bevy display units, clamped so bodies
/// remain visible as dots (minimum = 0.004 for Earth/Moon, 0.04 for Sun).
fn true_radius(radius_m: f64, display_per_m: f64, min: f32) -> f32 {
    ((radius_m * display_per_m) as f32).max(min)
}

/// Update `ScaleConfig` whenever the display-scale mode or custom factor changes.
pub fn sync_scale_config(
    mode: Res<DisplayScaleMode>,
    custom: Res<CustomMoonDistFactor>,
    mut scale: ResMut<ScaleConfig>,
) {
    if !mode.is_changed() && !custom.is_changed() { return; }
    let dp = scale.display_per_m;
    match *mode {
        DisplayScaleMode::Educational => {
            scale.moon_distance_factor = 40.0;
            scale.sun_radius   = EDU_SUN_RADIUS;
            scale.earth_radius = EDU_EARTH_RADIUS;
            scale.moon_radius  = EDU_MOON_RADIUS;
        }
        DisplayScaleMode::True => {
            scale.moon_distance_factor = 1.0;
            scale.sun_radius   = true_radius(SUN_RADIUS_M,   dp, 0.04);
            scale.earth_radius = true_radius(EARTH_RADIUS_M, dp, 0.0);
            scale.moon_radius  = true_radius(MOON_RADIUS_M,  dp, 0.0);
        }
        DisplayScaleMode::Custom => {
            scale.moon_distance_factor = custom.0;
            // Body sizes stay at educational defaults in custom mode; user has the size sliders.
            scale.sun_radius   = EDU_SUN_RADIUS;
            scale.earth_radius = EDU_EARTH_RADIUS;
            scale.moon_radius  = EDU_MOON_RADIUS;
        }
    }
}
