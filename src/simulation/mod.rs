use bevy::prelude::*;

pub mod clock;
pub mod state;

pub use clock::{OrbitFreezeActive, SliderDragActive};
use clock::{update_master_clock, MasterClock};
use state::{evaluate_model, ActiveModel, CurrentSimState};
use crate::astronomy::model::{learning::LearningParams, realistic::RealisticParams, AstronomyModel, LearningModel, RealisticModel};
use crate::astronomy::time::SimTime;
use crate::experiment::ExperimentOverrides;

#[derive(Resource, Default, Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum MoonRotationMode {
    #[default]
    Synchronous,
    NoRotation,
    Custom,
}

#[derive(Resource, Default, Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum SimModelKind {
    #[default]
    Learning,
    Realistic,
}

/// When true, apply simplified optical libration to the Moon in Realistic mode.
/// Toggles between ideal tidal lock (false) and librating tidal lock (true) — used in L-14.
#[derive(Resource)]
pub struct LibrationEnabled(pub bool);
impl Default for LibrationEnabled { fn default() -> Self { Self(true) } }

#[derive(Resource)]
pub struct MoonCustomPeriodDays(pub f64);
impl Default for MoonCustomPeriodDays { fn default() -> Self { Self(27.32) } }

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        let model = LearningModel::with_defaults();
        let initial_state = model.evaluate(SimTime::EPOCH);

        app.insert_resource(MasterClock::default())
            .init_resource::<OrbitFreezeActive>()
            .init_resource::<SliderDragActive>()
            .init_resource::<MoonRotationMode>()
            .init_resource::<MoonCustomPeriodDays>()
            .init_resource::<SimModelKind>()
            .init_resource::<LibrationEnabled>()
            .insert_resource(ActiveModel(Box::new(model)))
            .insert_resource(CurrentSimState(initial_state))
            .add_systems(
                Update,
                (update_master_clock, rebuild_model_on_mode_change, evaluate_model).chain(),
            );
    }
}

fn rebuild_model_on_mode_change(
    mode: Res<MoonRotationMode>,
    custom_period: Res<MoonCustomPeriodDays>,
    model_kind: Res<SimModelKind>,
    libration: Res<LibrationEnabled>,
    overrides: Res<ExperimentOverrides>,
    mut active_model: ResMut<ActiveModel>,
) {
    if !mode.is_changed() && !custom_period.is_changed()
        && !model_kind.is_changed() && !libration.is_changed()
        && !overrides.is_changed()
    {
        return;
    }

    match *model_kind {
        SimModelKind::Realistic => {
            let params = RealisticParams {
                earth_obliquity_rad:  overrides.axial_tilt_rad(),
                moon_inclination_rad: overrides.moon_inclination_rad(),
                earth_eccentricity:   overrides.eccentricity,
                libration:            libration.0,
            };
            active_model.0 = Box::new(RealisticModel::with_params(params));
        }
        SimModelKind::Learning => {
            let mut params = LearningParams::default();
            params.earth_obliquity_rad  = overrides.axial_tilt_rad();
            params.moon_inclination_rad = overrides.moon_inclination_rad();
            match *mode {
                MoonRotationMode::Synchronous => { /* default params: tidal_lock = true */ }
                MoonRotationMode::NoRotation  => {
                    params.moon_tidal_lock = false;
                    params.moon_free_rotation_period_s = 1e15;
                }
                MoonRotationMode::Custom => {
                    params.moon_tidal_lock = false;
                    params.moon_free_rotation_period_s = custom_period.0 * 86_400.0;
                }
            }
            active_model.0 = Box::new(LearningModel::new(params));
        }
    }
}
