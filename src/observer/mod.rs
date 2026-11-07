pub mod local_sky;
pub mod scene;

use bevy::prelude::*;

use local_sky::update_local_sky;
pub use local_sky::{LocalBody, LocalSky};
pub use scene::SurfaceBodySizeStep;

use scene::{draw_observer_horizon, draw_seasonal_arcs, draw_surface_path_arcs, spawn_observer_scene, update_sky_color, update_surface_bodies, update_surface_lights};

use crate::simulation::state::evaluate_model;

/// Altitude and azimuth of the Sun and Moon as seen from the surface observer.
///
/// Populated each frame from LocalSky (which uses topocentric positions).
/// Consumed by the info panel (ui/controls.rs) and the Moon-phase camera
/// (rendering/moon_phase.rs). Interface is unchanged from before SV-01.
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
        app.init_resource::<LocalSky>()
            .init_resource::<ObserverAltAz>()
            .init_resource::<SurfaceBodySizeStep>()
            .add_systems(Startup, spawn_observer_scene)
            .add_systems(
                Update,
                (update_local_sky, update_observer_alt_az, update_surface_bodies, update_surface_lights, update_sky_color)
                    .chain()
                    .after(evaluate_model),
            )
            .add_systems(PostUpdate, draw_observer_horizon)
            .add_systems(PostUpdate, draw_surface_path_arcs.after(evaluate_model))
            .add_systems(PostUpdate, draw_seasonal_arcs);
    }
}

/// Copy topocentric alt/az from LocalSky into ObserverAltAz.
///
/// LocalSky (computed by update_local_sky) uses r_obs instead of r_earth, so
/// the Moon's ~0–1° topocentric parallax is correctly reflected here.
pub fn update_observer_alt_az(sky: Res<LocalSky>, mut obs: ResMut<ObserverAltAz>) {
    obs.sun_alt_deg = sky.sun.alt_deg;
    obs.sun_az_deg = sky.sun.az_deg;
    obs.moon_alt_deg = sky.moon.alt_deg;
    obs.moon_az_deg = sky.moon.az_deg;
    obs.sun_above_horizon = sky.sun.above_horizon;
    obs.moon_above_horizon = sky.moon.above_horizon;
}
