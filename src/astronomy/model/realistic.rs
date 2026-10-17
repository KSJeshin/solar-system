use bevy::math::DVec3;

use crate::astronomy::{
    model::body_state::{AstronomyModel, BodyId, BodyState, SimulationState},
    orbit::{keplerian_position, KeplerianElements},
    rotation::{earth_rotation_params, rotation_at, tidal_lock_orientation},
    time::{
        constants::{
            EARTH_ARG_PERIAPSIS_RAD, EARTH_ECCENTRICITY, EARTH_MEAN_ANOMALY_J2000_RAD,
            EARTH_OBLIQUITY_RAD, EARTH_SEMI_MAJOR_AXIS_M, EARTH_SIDEREAL_DAY_S,
            EARTH_SIDEREAL_YEAR_S, MOON_ARG_PERIAPSIS_RAD, MOON_ASCENDING_NODE_J2000_RAD,
            MOON_ECCENTRICITY, MOON_INCLINATION_RAD, MOON_MEAN_ANOMALY_J2000_RAD,
            MOON_SEMI_MAJOR_AXIS_M, MOON_SIDEREAL_PERIOD_S, SUN_OBLIQUITY_RAD,
            SUN_SIDEREAL_ROTATION_S,
        },
        SimTime,
    },
};

fn earth_elements() -> KeplerianElements {
    KeplerianElements {
        semi_major_axis_m: EARTH_SEMI_MAJOR_AXIS_M,
        eccentricity: EARTH_ECCENTRICITY,
        inclination_rad: 0.0, // Earth defines the ecliptic
        omega_rad: 0.0,       // Ω = 0° for ecliptic frame
        arg_periapsis_rad: EARTH_ARG_PERIAPSIS_RAD,
        mean_anomaly0_rad: EARTH_MEAN_ANOMALY_J2000_RAD,
        epoch: SimTime::EPOCH,
        period_s: EARTH_SIDEREAL_YEAR_S,
    }
}

fn moon_elements() -> KeplerianElements {
    KeplerianElements {
        semi_major_axis_m: MOON_SEMI_MAJOR_AXIS_M,
        eccentricity: MOON_ECCENTRICITY,
        inclination_rad: MOON_INCLINATION_RAD,
        omega_rad: MOON_ASCENDING_NODE_J2000_RAD,
        arg_periapsis_rad: MOON_ARG_PERIAPSIS_RAD,
        mean_anomaly0_rad: MOON_MEAN_ANOMALY_J2000_RAD,
        epoch: SimTime::EPOCH,
        period_s: MOON_SIDEREAL_PERIOD_S,
    }
}

/// Compute the orbital pole (ecliptic frame) from the ascending node Ω and inclination i.
///
/// The normal to the orbital plane is: (sin Ω · sin i, −cos Ω · sin i, cos i).
fn orbital_pole_from_elements(elements: &KeplerianElements) -> DVec3 {
    let (i, o) = (elements.inclination_rad, elements.omega_rad);
    DVec3::new(o.sin() * i.sin(), -o.cos() * i.sin(), i.cos())
}

/// Realistic Model: Keplerian (elliptical) orbits derived analytically from master time.
///
/// Produces the same `SimulationState` struct as `LearningModel` so all cameras,
/// overlays, and UI work without any separate implementation.
pub struct RealisticModel;

impl AstronomyModel for RealisticModel {
    fn evaluate(&self, time: SimTime) -> SimulationState {
        // ── Sun ──────────────────────────────────────────────────────────────
        let sun_rot = earth_rotation_params(SUN_OBLIQUITY_RAD, SUN_SIDEREAL_ROTATION_S);
        let sun_state = BodyState {
            id: BodyId::Sun,
            position_m: DVec3::ZERO,
            orientation: rotation_at(&sun_rot, time),
        };

        // ── Earth ─────────────────────────────────────────────────────────────
        let earth_pos = keplerian_position(&earth_elements(), time);
        let earth_rot = earth_rotation_params(EARTH_OBLIQUITY_RAD, EARTH_SIDEREAL_DAY_S);
        let earth_state = BodyState {
            id: BodyId::Earth,
            position_m: earth_pos,
            orientation: rotation_at(&earth_rot, time),
        };

        // ── Moon ──────────────────────────────────────────────────────────────
        let moon_elements = moon_elements();
        let moon_pos_rel = keplerian_position(&moon_elements, time);
        let moon_pos = earth_pos + moon_pos_rel;

        let moon_pole = orbital_pole_from_elements(&moon_elements);
        let moon_orientation = tidal_lock_orientation(moon_pos_rel, moon_pole);

        let moon_state = BodyState {
            id: BodyId::Moon,
            position_m: moon_pos,
            orientation: moon_orientation,
        };

        SimulationState { time, sun: sun_state, earth: earth_state, moon: moon_state }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astronomy::time::constants::{
        AU_M, EARTH_SIDEREAL_YEAR_S, MOON_SEMI_MAJOR_AXIS_M,
    };

    fn model() -> RealisticModel {
        RealisticModel
    }

    #[test]
    fn sun_always_at_origin() {
        let m = model();
        for days in [0.0_f64, 100.0, 365.0, -30.0] {
            let state = m.evaluate(SimTime::from_days(days));
            assert_eq!(state.sun.position_m, DVec3::ZERO);
        }
    }

    #[test]
    fn earth_orbit_radius_within_ellipse_bounds() {
        let m = model();
        // Semi-major axis a, eccentricity e → periapsis a(1−e), apoapsis a(1+e).
        let a = EARTH_SEMI_MAJOR_AXIS_M;
        let e = EARTH_ECCENTRICITY;
        let r_min = a * (1.0 - e);
        let r_max = a * (1.0 + e);

        for days in [0.0_f64, 91.0, 182.0, 273.0] {
            let state = m.evaluate(SimTime::from_days(days));
            let r = state.earth.position_m.length();
            assert!(
                r >= r_min * (1.0 - 1e-9) && r <= r_max * (1.0 + 1e-9),
                "day {days}: r = {r:.3e}, expected [{r_min:.3e}, {r_max:.3e}]"
            );
        }
    }

    #[test]
    fn earth_full_period_returns_to_start() {
        let m = model();
        let p0 = m.evaluate(SimTime::EPOCH).earth.position_m;
        let p1 = m.evaluate(SimTime::from_seconds(EARTH_SIDEREAL_YEAR_S)).earth.position_m;
        let dist = (p1 - p0).length();
        let tol = AU_M * 1e-10;
        assert!(dist < tol, "Full-year Earth displacement = {dist:.3e} m");
    }

    #[test]
    fn moon_distance_from_earth_within_ellipse_bounds() {
        let m = model();
        let a = MOON_SEMI_MAJOR_AXIS_M;
        let e = MOON_ECCENTRICITY;
        let r_min = a * (1.0 - e);
        let r_max = a * (1.0 + e);

        for days in [0.0_f64, 7.0, 14.0, 21.0] {
            let state = m.evaluate(SimTime::from_days(days));
            let d = (state.moon.position_m - state.earth.position_m).length();
            assert!(
                d >= r_min * (1.0 - 1e-9) && d <= r_max * (1.0 + 1e-9),
                "day {days}: d = {d:.3e}, expected [{r_min:.3e}, {r_max:.3e}]"
            );
        }
    }

    #[test]
    fn tidal_lock_same_face_always_points_toward_earth() {
        let m = model();
        for days in [0.0_f64, 7.0, 14.0, 21.0] {
            let state = m.evaluate(SimTime::from_days(days));
            let moon_pos = state.moon.position_m;
            let earth_pos = state.earth.position_m;

            let toward_earth = (earth_pos - moon_pos).normalize();
            let moon_facing = state.moon.orientation * DVec3::X;

            let dot = toward_earth.dot(moon_facing);
            assert!(
                (dot - 1.0).abs() < 1e-6,
                "day={days}: dot={dot} (face not toward Earth)"
            );
        }
    }
}
