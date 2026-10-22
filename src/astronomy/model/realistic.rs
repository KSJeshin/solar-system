use bevy::math::{DQuat, DVec3};

use crate::astronomy::{
    model::body_state::{AstronomyModel, BodyId, BodyState, SimulationState},
    orbit::{eccentric_to_true_anomaly, keplerian_position, solve_kepler, KeplerianElements},
    rotation::{earth_rotation_params, rotation_at, tidal_lock_orientation},
    time::{
        constants::{
            EARTH_ARG_PERIAPSIS_RAD, EARTH_ECCENTRICITY, EARTH_MEAN_ANOMALY_J2000_RAD,
            EARTH_OBLIQUITY_RAD, EARTH_SEMI_MAJOR_AXIS_M, EARTH_SIDEREAL_DAY_S,
            EARTH_SIDEREAL_YEAR_S, MOON_ANOMALISTIC_PERIOD_S, MOON_ARG_PERIAPSIS_RAD,
            MOON_ASCENDING_NODE_J2000_RAD, MOON_ECCENTRICITY, MOON_INCLINATION_RAD,
            MOON_MEAN_ANOMALY_J2000_RAD, MOON_NODE_REGRESSION_RATE_DEG_PER_DAY,
            MOON_PERIGEE_PRECESSION_RATE_DEG_PER_DAY, MOON_SEMI_MAJOR_AXIS_M, SECONDS_PER_DAY,
            SUN_OBLIQUITY_RAD, SUN_SIDEREAL_ROTATION_S,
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

fn moon_elements(time: SimTime) -> KeplerianElements {
    let t_days = time.seconds / SECONDS_PER_DAY;
    let deg_to_rad = std::f64::consts::PI / 180.0;
    // Ascending node regresses ~19.34°/yr (period 18.60 yr)
    let omega_rad = MOON_ASCENDING_NODE_J2000_RAD
        + MOON_NODE_REGRESSION_RATE_DEG_PER_DAY * t_days * deg_to_rad;
    // Argument of perigee precesses ~40.66°/yr (period 8.85 yr)
    let arg_periapsis_rad = MOON_ARG_PERIAPSIS_RAD
        + MOON_PERIGEE_PRECESSION_RATE_DEG_PER_DAY * t_days * deg_to_rad;
    KeplerianElements {
        semi_major_axis_m: MOON_SEMI_MAJOR_AXIS_M,
        eccentricity: MOON_ECCENTRICITY,
        inclination_rad: MOON_INCLINATION_RAD,
        omega_rad,
        arg_periapsis_rad,
        mean_anomaly0_rad: MOON_MEAN_ANOMALY_J2000_RAD,
        epoch: SimTime::EPOCH,
        period_s: MOON_ANOMALISTIC_PERIOD_S,
    }
}

/// Compute the orbital pole (ecliptic frame) from the ascending node Ω and inclination i.
///
/// The normal to the orbital plane is: (sin Ω · sin i, −cos Ω · sin i, cos i).
fn orbital_pole_from_elements(elements: &KeplerianElements) -> DVec3 {
    let (i, o) = (elements.inclination_rad, elements.omega_rad);
    DVec3::new(o.sin() * i.sin(), -o.cos() * i.sin(), i.cos())
}

/// Half-angle of Moon's equatorial plane inclination to its orbital plane (Cassini 3rd law).
/// Source: ~6.688° — difference between orbital inclination to ecliptic (5.145°)
/// and equatorial inclination to ecliptic (1.543°) in the opposing Cassini configuration.
const MOON_EQUATOR_TO_ORBIT_RAD: f64 = 6.688 * std::f64::consts::PI / 180.0;

/// Parameters that can be overridden for experiment mode.
#[derive(Debug, Clone)]
pub struct RealisticParams {
    pub earth_obliquity_rad:   f64,
    pub moon_inclination_rad:  f64,
    pub earth_eccentricity:    f64,
    pub libration:             bool,
}

impl Default for RealisticParams {
    fn default() -> Self {
        Self {
            earth_obliquity_rad:  EARTH_OBLIQUITY_RAD,
            moon_inclination_rad: MOON_INCLINATION_RAD,
            earth_eccentricity:   EARTH_ECCENTRICITY,
            libration:            true,
        }
    }
}

/// Realistic Model: Keplerian (elliptical) orbits derived analytically from master time.
///
/// Produces the same `SimulationState` struct as `LearningModel` so all cameras,
/// overlays, and UI work without any separate implementation.
pub struct RealisticModel {
    pub params: RealisticParams,
}

impl RealisticModel {
    pub fn new(libration: bool) -> Self {
        Self { params: RealisticParams { libration, ..Default::default() } }
    }

    pub fn with_params(params: RealisticParams) -> Self { Self { params } }
}

impl Default for RealisticModel {
    fn default() -> Self { Self::new(true) }
}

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
        let mut earth_elems = earth_elements();
        earth_elems.eccentricity = self.params.earth_eccentricity;
        let earth_pos = keplerian_position(&earth_elems, time);
        let earth_rot = earth_rotation_params(self.params.earth_obliquity_rad, EARTH_SIDEREAL_DAY_S);
        let earth_state = BodyState {
            id: BodyId::Earth,
            position_m: earth_pos,
            orientation: rotation_at(&earth_rot, time),
        };

        // ── Moon ──────────────────────────────────────────────────────────────
        let mut moon_elements = moon_elements(time);
        moon_elements.inclination_rad = self.params.moon_inclination_rad;
        let moon_pos_rel = keplerian_position(&moon_elements, time);
        let moon_pos = earth_pos + moon_pos_rel;

        let moon_pole = orbital_pole_from_elements(&moon_elements);
        let mut moon_orientation = tidal_lock_orientation(moon_pos_rel, moon_pole);

        if self.params.libration {
            use std::f64::consts::TAU;
            let dt          = time.seconds - moon_elements.epoch.seconds;
            let mean_motion = TAU / moon_elements.period_s;
            let mean_anom   = moon_elements.mean_anomaly0_rad + mean_motion * dt;
            let ecc_anom    = solve_kepler(mean_anom, moon_elements.eccentricity);
            let true_anom   = eccentric_to_true_anomaly(ecc_anom, moon_elements.eccentricity);

            // Longitude libration (equation of centre, 1st order): ±6.3° peak.
            let delta_lon = 2.0 * moon_elements.eccentricity * mean_anom.sin();

            // Latitude libration (equatorial tilt from orbital plane): ±6.7° peak.
            let arg_lat   = moon_elements.arg_periapsis_rad + true_anom;
            let delta_lat = MOON_EQUATOR_TO_ORBIT_RAD * arg_lat.sin();

            // Longitude: rock east/west around orbital pole.
            let lon_rot = DQuat::from_axis_angle(moon_pole, delta_lon);

            // Latitude: rock north/south around the east direction.
            let toward_earth = (-moon_pos_rel).normalize();
            let east = moon_pole.cross(toward_earth);
            if east.length_squared() > 0.01 {
                let lat_rot = DQuat::from_axis_angle(east.normalize(), delta_lat);
                moon_orientation = lat_rot * (lon_rot * moon_orientation);
            } else {
                moon_orientation = lon_rot * moon_orientation;
            }
        }

        let moon_state = BodyState {
            id: BodyId::Moon,
            position_m: moon_pos,
            orientation: moon_orientation,
        };

        SimulationState {
            time,
            sun: sun_state,
            earth: earth_state,
            moon: moon_state,
            moon_omega_rad: moon_elements.omega_rad,
            moon_arg_periapsis_rad: moon_elements.arg_periapsis_rad,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astronomy::time::constants::{
        AU_M, EARTH_SIDEREAL_YEAR_S, MOON_PERIGEE_PRECESSION_RATE_DEG_PER_DAY,
        MOON_SEMI_MAJOR_AXIS_M,
    };

    fn model() -> RealisticModel {
        RealisticModel::new(false)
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
    fn ascending_node_regresses_over_18_6_years() {
        // One full nodal cycle = 6793.5 days; halfway should be ~180° change.
        let half_cycle_days = 6793.5 / 2.0;
        let e0 = moon_elements(SimTime::EPOCH);
        let e1 = moon_elements(SimTime::from_days(half_cycle_days));
        let delta_deg = (e1.omega_rad - e0.omega_rad).to_degrees();
        // ~180° regression (negative) over half a cycle
        assert!(
            (delta_deg + 180.0).abs() < 1.0,
            "half-cycle node change should be ~-180°, got {delta_deg:.2}°"
        );
    }

    #[test]
    fn perigee_precesses_over_6_years() {
        // The argument-of-perigee (omega) cycle = 360 / 0.164358 deg/day ≈ 2190.5 days (6.0 yr).
        // This is distinct from the longitude-of-perigee (varpi) cycle of 8.85 yr.
        // At half cycle (1095.25 days), omega should change by ~180°.
        let half_cycle_days = (360.0 / MOON_PERIGEE_PRECESSION_RATE_DEG_PER_DAY) / 2.0;
        let e0 = moon_elements(SimTime::EPOCH);
        let e1 = moon_elements(SimTime::from_days(half_cycle_days));
        let delta_deg = (e1.arg_periapsis_rad - e0.arg_periapsis_rad).to_degrees();
        assert!(
            (delta_deg - 180.0).abs() < 1.0,
            "half-cycle omega change should be ~+180°, got {delta_deg:.2}°"
        );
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
