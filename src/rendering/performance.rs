use bevy::prelude::*;

/// User-selectable rendering quality preset.
/// Controls gizmo segment counts; does not affect the simulation or astronomical accuracy.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum PerformanceProfile {
    /// Reduced segment counts for lower-end hardware.
    Performance,
    /// Default quality — matches the original hand-tuned segment values.
    #[default]
    Balanced,
    /// Higher segment counts for smoother circles on capable hardware.
    High,
}

impl PerformanceProfile {
    /// Multiplier applied to Balanced baseline segment counts.
    pub fn gizmo_scale(self) -> f32 {
        match self {
            Self::Performance => 0.25,
            Self::Balanced    => 1.0,
            Self::High        => 2.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Performance => "Perf",
            Self::Balanced    => "Bal",
            Self::High        => "High",
        }
    }
}

/// Pre-scaled segment counts derived from the current PerformanceProfile.
/// Overlay drawing systems read from here instead of using hardcoded literals.
/// Updated by sync_gizmo_segments whenever the profile changes.
#[derive(Resource)]
pub struct GizmoSegments {
    /// Large orbit rings (Earth's annual orbit, ellipse resolution).
    pub orbit_major: u32,
    /// Smaller orbit rings (Moon's monthly orbit).
    pub orbit_minor: u32,
    /// Medium rings (equator lines, terminator, etc.).
    pub ring_medium: u32,
}

impl Default for GizmoSegments {
    fn default() -> Self {
        Self::from_profile(PerformanceProfile::Balanced)
    }
}

impl GizmoSegments {
    pub fn from_profile(p: PerformanceProfile) -> Self {
        let s = p.gizmo_scale();
        Self {
            orbit_major: ((2880.0 * s) as u32).max(12),
            orbit_minor: ((1440.0 * s) as u32).max(12),
            ring_medium: ((64.0   * s) as u32).max(8),
        }
    }
}

/// Re-derive GizmoSegments whenever PerformanceProfile changes.
pub fn sync_gizmo_segments(
    profile: Res<PerformanceProfile>,
    mut segments: ResMut<GizmoSegments>,
) {
    if !profile.is_changed() { return; }
    *segments = GizmoSegments::from_profile(*profile);
}
