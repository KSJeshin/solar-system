use bevy::prelude::*;
use crate::astronomy::time::SimTime;
use crate::camera::controller::CameraFollowTarget;
use crate::rendering::scale::DisplayScaleMode;
use crate::simulation::{MoonRotationMode, SimModelKind};

// ── Scenario IDs ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ScenarioId {
    L01, L02, L03, L04, L05, L06, L07, L08, L09, L10,
    L11, L12, L13, L14, L15, L16, L17, L18,
}

impl ScenarioId {
    pub fn label(self) -> &'static str {
        match self {
            Self::L01 => "L-01", Self::L02 => "L-02", Self::L03 => "L-03",
            Self::L04 => "L-04", Self::L05 => "L-05", Self::L06 => "L-06",
            Self::L07 => "L-07", Self::L08 => "L-08", Self::L09 => "L-09",
            Self::L10 => "L-10", Self::L11 => "L-11", Self::L12 => "L-12",
            Self::L13 => "L-13", Self::L14 => "L-14", Self::L15 => "L-15",
            Self::L16 => "L-16", Self::L17 => "L-17", Self::L18 => "L-18",
        }
    }

    pub fn all() -> &'static [ScenarioId] {
        &[
            Self::L01, Self::L02, Self::L03, Self::L04, Self::L05,
            Self::L06, Self::L07, Self::L08, Self::L09, Self::L10,
            Self::L11, Self::L12, Self::L13, Self::L14, Self::L15,
            Self::L16, Self::L17, Self::L18,
        ]
    }
}

// ── Specs ─────────────────────────────────────────────────────────────────────

/// Per-overlay override: `None` = leave unchanged, `Some(b)` = force to b.
#[derive(Debug, Clone, Default)]
pub struct OverlaySpec {
    pub labels: Option<bool>,
    pub orientation: Option<bool>,
    pub orbits: Option<bool>,
    pub body_lines: Option<bool>,
    pub rotation_axes: Option<bool>,
    pub equator: Option<bool>,
    pub terminator: Option<bool>,
    pub inertial_ref: Option<bool>,
    pub sun_rays: Option<bool>,
    pub observer: Option<bool>,
    pub tropics: Option<bool>,
    pub geo_grid: Option<bool>,
    pub ecliptic_plane: Option<bool>,
    pub earth_eq_plane: Option<bool>,
    pub lunar_nodes: Option<bool>,
    pub horizon: Option<bool>,
    pub sun_path: Option<bool>,
    pub moon_path: Option<bool>,
    pub month_labels: Option<bool>,
    pub eclipse_shadows: Option<bool>,
}

impl OverlaySpec {
    /// All overlays explicitly off — use as base for step-1 setup via struct-update syntax.
    pub fn all_off() -> Self {
        Self {
            labels: Some(false), orientation: Some(false), orbits: Some(false),
            body_lines: Some(false), rotation_axes: Some(false), equator: Some(false),
            terminator: Some(false), inertial_ref: Some(false), sun_rays: Some(false),
            observer: Some(false), tropics: Some(false), geo_grid: Some(false),
            ecliptic_plane: Some(false), earth_eq_plane: Some(false), lunar_nodes: Some(false),
            horizon: Some(false), sun_path: Some(false), moon_path: Some(false),
            month_labels: Some(false), eclipse_shadows: Some(false),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SimSpec {
    pub time: Option<SimTime>,
    pub playing: Option<bool>,
    /// Index into `SPEED_PRESETS`.
    pub speed_preset: Option<usize>,
    pub model_kind: Option<SimModelKind>,
    pub moon_rotation: Option<MoonRotationMode>,
    pub scale_mode: Option<DisplayScaleMode>,
}

#[derive(Debug, Clone, Default)]
pub struct CameraSpec {
    pub follow: Option<CameraFollowTarget>,
}

// ── Step ──────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct ScenarioStep {
    pub text: &'static str,
    pub sim: Option<SimSpec>,
    pub camera: Option<CameraSpec>,
    pub overlays: Option<OverlaySpec>,
}

impl ScenarioStep {
    pub fn text(text: &'static str) -> Self {
        Self { text, sim: None, camera: None, overlays: None }
    }

    pub fn with_sim(mut self, sim: SimSpec) -> Self {
        self.sim = Some(sim);
        self
    }

    pub fn with_camera(mut self, cam: CameraSpec) -> Self {
        self.camera = Some(cam);
        self
    }

    pub fn with_overlays(mut self, ov: OverlaySpec) -> Self {
        self.overlays = Some(ov);
        self
    }
}

// ── Scenario & Registry ───────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Scenario {
    pub id: ScenarioId,
    pub title: &'static str,
    pub description: &'static str,
    pub steps: Vec<ScenarioStep>,
}

#[derive(Resource)]
pub struct ScenarioRegistry {
    pub scenarios: Vec<Scenario>,
}

impl ScenarioRegistry {
    pub fn get(&self, id: ScenarioId) -> Option<&Scenario> {
        self.scenarios.iter().find(|s| s.id == id)
    }
}

// ── Controller ────────────────────────────────────────────────────────────────

#[derive(Resource, Default)]
pub struct ScenarioController {
    pub active: Option<ScenarioId>,
    pub step_index: usize,
}

// ── Events ────────────────────────────────────────────────────────────────────

#[derive(Event, Clone, Copy, Debug)]
pub enum ScenarioCmd {
    Load(ScenarioId),
    Next,
    Prev,
    Exit,
}
