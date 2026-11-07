use bevy::math::DVec3;
use bevy::prelude::*;

use crate::astronomy::coordinates::{altitude_azimuth, observer_local_frame};
use crate::astronomy::time::constants::{EARTH_RADIUS_M, MOON_RADIUS_M, SUN_RADIUS_M};
use crate::rendering::orientation::{ObserverLatDeg, ObserverLonDeg};
use crate::simulation::state::CurrentSimState;

/// A single sky body as seen from the surface observer.
#[derive(Clone, Default)]
pub struct LocalBody {
    /// Unit direction in observer-scene Bevy frame: X = East, Y = Up, Z = -North.
    pub dir: Vec3,
    pub alt_deg: f64,
    pub az_deg: f64,
    pub ang_radius_rad: f64,
    pub above_horizon: bool,
}

/// Topocentric sky state for the surface observer, updated every frame from SimulationState.
///
/// All positions are computed from the observer's actual position on the Earth's surface
/// (r_obs = earth_centre + R_earth * zenith), not from the geocentric Earth centre.
/// This correctly accounts for lunar parallax (~0–1°) and solar parallax (~0.00°).
#[derive(Resource, Default)]
pub struct LocalSky {
    pub sun: LocalBody,
    pub moon: LocalBody,
    /// Illuminated fraction of the Moon's disc: 0.0 = new moon, 1.0 = full moon.
    pub moon_illum_fraction: f64,
}

pub fn update_local_sky(
    sim_state: Res<CurrentSimState>,
    lat_deg: Res<ObserverLatDeg>,
    lon_deg: Res<ObserverLonDeg>,
    mut sky: ResMut<LocalSky>,
) {
    let state = &sim_state.0;

    // Clamp latitude to avoid pole singularity (azimuth undefined at ±90°).
    let lat = lat_deg.0.clamp(-89.99, 89.99);
    let lon = lon_deg.0;

    // ── Step A: observer position in ecliptic frame ───────────────────────────
    let lat_r = lat.to_radians();
    let lon_r = lon.to_radians();
    // Body-fixed direction toward the observer (body-fixed +Z = geographic north pole).
    let body_dir = DVec3::new(
        lat_r.cos() * lon_r.cos(),
        lat_r.cos() * lon_r.sin(),
        lat_r.sin(),
    );
    // Rotate to ecliptic frame using Earth's current orientation quaternion.
    let zenith_ecl = state.earth.orientation * body_dir;
    let r_obs = state.earth.position_m + EARTH_RADIUS_M * zenith_ecl;

    // ── Step B: ENU basis at the observer (ecliptic frame) ───────────────────
    // Reuses the validated observer_local_frame function from astronomy/coordinates.
    let (zenith, north, east) = observer_local_frame(lat, lon, state.earth.orientation);

    // ── Step C–F: Sun (topocentric) ───────────────────────────────────────────
    let v_sun = state.sun.position_m - r_obs;
    let d_sun = v_sun.length();
    let (sun_alt, sun_az) = altitude_azimuth(v_sun.normalize_or_zero(), zenith, north, east);
    let sun_dir = enu_to_bevy(v_sun, east, north, zenith);
    let sun_ang_r = (SUN_RADIUS_M / d_sun).asin();

    // ── Step C–F: Moon (topocentric) ──────────────────────────────────────────
    let v_moon = state.moon.position_m - r_obs;
    let d_moon = v_moon.length();
    let (moon_alt, moon_az) = altitude_azimuth(v_moon.normalize_or_zero(), zenith, north, east);
    let moon_dir = enu_to_bevy(v_moon, east, north, zenith);
    let moon_ang_r = (MOON_RADIUS_M / d_moon).asin();

    // ── Step G: Moon illumination fraction ───────────────────────────────────
    // Phase angle psi: angle at the Moon between the Sun direction and the observer direction.
    let s = (state.sun.position_m - state.moon.position_m).normalize_or_zero();
    let o = (r_obs - state.moon.position_m).normalize_or_zero();
    let psi = s.dot(o).clamp(-1.0, 1.0).acos();
    let illum = (1.0 + psi.cos()) / 2.0;

    sky.sun = LocalBody {
        dir: sun_dir,
        alt_deg: sun_alt,
        az_deg: sun_az,
        ang_radius_rad: sun_ang_r,
        above_horizon: sun_alt > 0.0,
    };
    sky.moon = LocalBody {
        dir: moon_dir,
        alt_deg: moon_alt,
        az_deg: moon_az,
        ang_radius_rad: moon_ang_r,
        above_horizon: moon_alt > 0.0,
    };
    sky.moon_illum_fraction = illum;
}

/// Project a topocentric vector onto the observer's ENU basis and return a unit
/// direction in the observer-scene Bevy frame (X = East, Y = Up, Z = -North).
///
/// v: topocentric vector in metres (ecliptic frame), typically body_pos − r_obs.
fn enu_to_bevy(v: DVec3, east: DVec3, north: DVec3, zenith: DVec3) -> Vec3 {
    let d = v.length();
    if d < 1.0 {
        // Degenerate (body at observer position): default to facing North.
        return Vec3::NEG_Z;
    }
    // Dot products give ENU components in metres; normalize_or_zero produces the unit vector.
    // Convention: X = E, Y = U, Z = -N  →  Z component carries a sign flip.
    let ce = v.dot(east);
    let cu = v.dot(zenith);
    let cn = v.dot(north);
    Vec3::new(ce as f32, cu as f32, -cn as f32).normalize_or_zero()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::DQuat;
    use crate::astronomy::time::constants::{AU_M, MOON_SEMI_MAJOR_AXIS_M};

    // ── Direction convention ──────────────────────────────────────────────────

    #[test]
    fn north_maps_to_neg_z_in_observer_frame() {
        let orient = DQuat::IDENTITY;
        let (zenith, north, east) = observer_local_frame(45.0, 0.0, orient);
        // Vector pointing North on the horizon, at a realistic distance.
        let v = north * 1_000_000_000.0_f64;
        let dir = enu_to_bevy(v, east, north, zenith);
        assert!(
            (dir - Vec3::new(0.0, 0.0, -1.0)).length() < 1e-5,
            "North should map to (0,0,-1) in observer frame, got {dir:?}"
        );
    }

    #[test]
    fn east_maps_to_pos_x_in_observer_frame() {
        let orient = DQuat::IDENTITY;
        let (zenith, north, east) = observer_local_frame(45.0, 0.0, orient);
        let v = east * 1_000_000_000.0_f64;
        let dir = enu_to_bevy(v, east, north, zenith);
        assert!(
            (dir - Vec3::new(1.0, 0.0, 0.0)).length() < 1e-5,
            "East should map to (1,0,0) in observer frame, got {dir:?}"
        );
    }

    #[test]
    fn zenith_maps_to_pos_y_in_observer_frame() {
        let orient = DQuat::IDENTITY;
        let (zenith, north, east) = observer_local_frame(45.0, 0.0, orient);
        let v = zenith * 1_000_000_000.0_f64;
        let dir = enu_to_bevy(v, east, north, zenith);
        assert!(
            (dir - Vec3::new(0.0, 1.0, 0.0)).length() < 1e-5,
            "Zenith should map to (0,1,0) in observer frame, got {dir:?}"
        );
    }

    // ── Angular radii ─────────────────────────────────────────────────────────

    #[test]
    fn sun_angular_radius_at_mean_distance() {
        let ang_r = (SUN_RADIUS_M / AU_M).asin();
        // Expected ≈ 0.004663 rad (0.267°)
        assert!(
            (ang_r - 0.004663).abs() < 0.0002,
            "Sun angular radius at 1 AU: expected ~0.004663 rad, got {ang_r:.6}"
        );
    }

    #[test]
    fn moon_angular_radius_larger_at_perigee_than_apogee() {
        let d_perigee = 356_500_000.0_f64;
        let d_apogee  = 406_700_000.0_f64;
        let r_perigee = (MOON_RADIUS_M / d_perigee).asin();
        let r_apogee  = (MOON_RADIUS_M / d_apogee).asin();
        assert!(r_perigee > r_apogee, "perigee angular radius must exceed apogee");
        assert!((r_perigee - 0.004876).abs() < 0.0003,
            "perigee ang radius ≈ 0.004876 rad, got {r_perigee:.6}");
        assert!((r_apogee  - 0.004277).abs() < 0.0003,
            "apogee ang radius ≈ 0.004277 rad, got {r_apogee:.6}");
    }

    // ── Moon illumination fraction ────────────────────────────────────────────

    #[test]
    fn moon_illum_new_moon() {
        // New moon: Moon is between Earth and Sun.
        // From the Moon: Sun is ahead (+X), observer/Earth is behind (-X).
        // psi = π → cos(π) = -1 → illum = (1 + -1)/2 = 0.
        let s = DVec3::new(1.0, 0.0, 0.0);   // Moon → Sun
        let o = DVec3::new(-1.0, 0.0, 0.0);  // Moon → observer
        let psi = s.dot(o).clamp(-1.0, 1.0).acos();
        let illum = (1.0 + psi.cos()) / 2.0;
        assert!(illum < 0.01, "new moon illumination should be ~0, got {illum:.4}");
    }

    #[test]
    fn moon_illum_full_moon() {
        // Full moon: Moon is on the far side of Earth from the Sun.
        // From the Moon: Sun is in direction +X, observer/Earth is also roughly +X.
        // psi = 0 → cos(0) = 1 → illum = (1 + 1)/2 = 1.
        let s = DVec3::new(1.0, 0.0, 0.0);  // Moon → Sun
        let o = DVec3::new(1.0, 0.0, 0.0);  // Moon → observer (same side)
        let psi = s.dot(o).clamp(-1.0, 1.0).acos();
        let illum = (1.0 + psi.cos()) / 2.0;
        assert!(illum > 0.99, "full moon illumination should be ~1, got {illum:.4}");
    }

    // ── Topocentric parallax ──────────────────────────────────────────────────

    #[test]
    fn moon_topocentric_parallax_differs_from_geocentric() {
        // Setup: Earth at origin, identity orientation (body-fixed = ecliptic).
        // Observer at lat=0, lon=0: zenith = ecliptic +X.
        // Moon placed in the East direction (ecliptic +Y) at mean distance.
        // Geocentric alt ≈ asin(R_earth / Moon_dist) ≈ 0.95°.
        // Topocentric alt = 0° exactly (Moon is on the observer's horizon, shifted by parallax).
        let orient = DQuat::IDENTITY;
        let lat = 0.0_f64;
        let lon = 0.0_f64;

        // With identity orientation, lat=0 lon=0: zenith=(1,0,0), east=(0,1,0), north=(0,0,1).
        // Moon is due East of the Earth centre at mean distance.
        let moon_pos = DVec3::new(EARTH_RADIUS_M, MOON_SEMI_MAJOR_AXIS_M, 0.0);
        let earth_pos = DVec3::ZERO;

        let (zenith, north, east) = observer_local_frame(lat, lon, orient);

        // Geocentric altitude.
        let v_geo = (moon_pos - earth_pos).normalize_or_zero();
        let (geo_alt, _) = altitude_azimuth(v_geo, zenith, north, east);

        // Topocentric altitude.
        let lat_r = lat.to_radians();
        let lon_r = lon.to_radians();
        let body_dir = DVec3::new(
            lat_r.cos() * lon_r.cos(),
            lat_r.cos() * lon_r.sin(),
            lat_r.sin(),
        );
        let r_obs = earth_pos + EARTH_RADIUS_M * (orient * body_dir);
        let v_topo = (moon_pos - r_obs).normalize_or_zero();
        let (topo_alt, _) = altitude_azimuth(v_topo, zenith, north, east);

        let diff = (geo_alt - topo_alt).abs();
        assert!(diff > 0.0,
            "topocentric and geocentric altitudes must differ near the horizon");
        assert!(diff < 1.1,
            "lunar parallax shift must be < 1.1°, got {diff:.4}°");
    }
}
