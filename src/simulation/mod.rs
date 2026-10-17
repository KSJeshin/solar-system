use bevy::prelude::*;

pub mod clock;
pub mod state;

pub use clock::{OrbitFreezeActive, SliderDragActive};
use clock::{update_master_clock, MasterClock};
use state::{evaluate_model, ActiveModel, CurrentSimState};
use crate::astronomy::model::{AstronomyModel, LearningModel};
use crate::astronomy::time::SimTime;

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        let model = LearningModel::with_defaults();
        let initial_state = model.evaluate(SimTime::EPOCH);

        app.insert_resource(MasterClock::default())
            .init_resource::<OrbitFreezeActive>()
            .init_resource::<SliderDragActive>()
            .insert_resource(ActiveModel(Box::new(model)))
            .insert_resource(CurrentSimState(initial_state))
            .add_systems(Update, (update_master_clock, evaluate_model).chain());
    }
}
