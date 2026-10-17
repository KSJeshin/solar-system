use bevy::prelude::*;

use crate::astronomy::illumination::{compute_moon_phase, MoonPhaseData};
use crate::simulation::state::CurrentSimState;

/// Computed moon phase info updated each frame from `CurrentSimState`.
#[derive(Resource)]
pub struct CurrentMoonPhase(pub MoonPhaseData);

impl Default for CurrentMoonPhase {
    fn default() -> Self {
        use crate::astronomy::illumination::MoonPhase;
        Self(MoonPhaseData {
            illuminated_fraction: 0.0,
            phase: MoonPhase::New,
            elongation_deg: 0.0,
            earth_sun_dist_m: 1.496e11,
            earth_moon_dist_m: 3.844e8,
        })
    }
}

pub fn update_moon_phase_info(
    sim_state: Res<CurrentSimState>,
    mut moon_phase: ResMut<CurrentMoonPhase>,
) {
    let s = &sim_state.0;
    moon_phase.0 = compute_moon_phase(s.sun.position_m, s.earth.position_m, s.moon.position_m);
}

pub struct InformationPlugin;

impl Plugin for InformationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CurrentMoonPhase>()
            .add_systems(Update, update_moon_phase_info);
    }
}
