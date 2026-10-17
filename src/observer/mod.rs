use bevy::prelude::*;
use crate::astronomy::coordinates::{altitude_azimuth, observer_local_frame};
use crate::rendering::orientation::{ObserverLatDeg, ObserverLonDeg};
use crate::simulation::state::CurrentSimState;

/// Altitude and azimuth of the Sun and Moon as seen from the surface observer.
#[derive(Resource, Default)]
pub struct ObserverAltAz {
    pub sun_alt_deg: f64,
    pub sun_az_deg: f64,
    pub moon_alt_deg: f64,
    pub moon_az_deg: f64,
    pub sun_above_horizon: bool,
    pub moon_above_horizon: bool,
}

pub struct ObserverPlugin;

impl Plugin for ObserverPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ObserverAltAz>()
            .add_systems(Update, update_observer_alt_az);
    }
}

pub fn update_observer_alt_az(
    sim_state: Res<CurrentSimState>,
    lat_deg: Res<ObserverLatDeg>,
    lon_deg: Res<ObserverLonDeg>,
    mut obs: ResMut<ObserverAltAz>,
) {
    let state = &sim_state.0;
    let earth_orient = state.earth.orientation;

    let (zenith, north, east) = observer_local_frame(lat_deg.0, lon_deg.0, earth_orient);

    let sun_dir = (state.sun.position_m - state.earth.position_m).normalize();
    let (sun_alt, sun_az) = altitude_azimuth(sun_dir, zenith, north, east);

    let moon_dir = (state.moon.position_m - state.earth.position_m).normalize();
    let (moon_alt, moon_az) = altitude_azimuth(moon_dir, zenith, north, east);

    obs.sun_alt_deg = sun_alt;
    obs.sun_az_deg = sun_az;
    obs.moon_alt_deg = moon_alt;
    obs.moon_az_deg = moon_az;
    obs.sun_above_horizon = sun_alt > 0.0;
    obs.moon_above_horizon = moon_alt > 0.0;
}
