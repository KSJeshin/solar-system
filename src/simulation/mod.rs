use bevy::prelude::*;

pub mod clock;
pub mod state;

pub use clock::{OrbitFreezeActive, SliderDragActive};
use clock::{update_master_clock, MasterClock};
use state::{evaluate_model, ActiveModel, CurrentSimState};
use crate::astronomy::model::{learning::LearningParams, AstronomyModel, LearningModel};
use crate::astronomy::time::SimTime;

#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub enum MoonRotationMode {
    #[default]
    Synchronous,
    NoRotation,
    Custom,
}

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
    mut active_model: ResMut<ActiveModel>,
) {
    if !mode.is_changed() && !custom_period.is_changed() { return; }
    let mut params = LearningParams::default();
    match *mode {
        MoonRotationMode::Synchronous => { /* default params: tidal_lock = true */ }
        MoonRotationMode::NoRotation  => {
            params.moon_tidal_lock = false;
            params.moon_free_rotation_period_s = 1e15; // effectively fixed in inertial space
        }
        MoonRotationMode::Custom => {
            params.moon_tidal_lock = false;
            params.moon_free_rotation_period_s = custom_period.0 * 86_400.0;
        }
    }
    active_model.0 = Box::new(LearningModel::new(params));
}
