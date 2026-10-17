use bevy::prelude::*;
use crate::astronomy::model::{AstronomyModel, SimulationState};
use super::clock::MasterClock;

#[derive(Resource)]
pub struct ActiveModel(pub Box<dyn AstronomyModel>);

#[derive(Resource)]
pub struct CurrentSimState(pub SimulationState);

pub fn evaluate_model(
    model: Res<ActiveModel>,
    clock: Res<MasterClock>,
    mut state: ResMut<CurrentSimState>,
) {
    state.0 = model.0.evaluate(clock.sim_time);
}
