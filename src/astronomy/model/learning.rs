use bevy::math::DVec3;

use crate::astronomy::{
    model::body_state::{AstronomyModel, BodyId, BodyState, SimulationState},
    orbit::{circular_position, CircularElements},
    rotation::{earth_rotation_params, rotation_at, tidal_lock_orientation},
    time::{
        constants::{
            EARTH_MEAN_LONGITUDE_J2000_RAD, EARTH_MOON_MASS_RATIO, EARTH_OBLIQUITY_RAD,
            EARTH_SEMI_MAJOR_AXIS_M, EARTH_SIDEREAL_DAY_S, EARTH_SIDEREAL_YEAR_S,
            MOON_ARG_PERIAPSIS_RAD, MOON_ASCENDING_NODE_J2000_RAD, MOON_INCLINATION_RAD,
            MOON_MEAN_LONGITUDE_J2000_RAD, MOON_SEMI_MAJOR_AXIS_M, MOON_SIDEREAL_PERIOD_S,
            SUN_OBLIQUITY_RAD, SUN_SIDEREAL_ROTATION_S,
        },
        SimTime,
    },
};

/// Parameters that can be overridden for educational comparison (e.g. set tilt to 0°).
#[derive(Debug, Clone)]
pub struct LearningParams {
    /// Earth axial obliquity (radians). Default: EARTH_OBLIQUITY_RAD (23.44°).
    pub earth_obliquity_rad: f64,
    /// Moon orbital inclination (radians). Default: MOON_INCLINATION_RAD (5.145°).
    pub moon_inclination_rad: f64,
    /// Whether the Moon has ideal tidal locking (true) or free rotation (false).
    pub moon_tidal_lock: bool,
    /// Moon's rotation period when not tidally locked (seconds). Ignored when tidal_lock=true.
    pub moon_free_rotation_period_s: f64,
}

impl Default for LearningParams {
    fn default() -> Self {
        Self {
            earth_obliquity_rad: EARTH_OBLIQUITY_RAD,
            moon_inclination_rad: MOON_INCLINATION_RAD,
            moon_tidal_lock: true,
            moon_free_rotation_period_s: MOON_SIDEREAL_PERIOD_S * 0.5,
        }
    }
}

/// Learning Model: circular orbits with constant angular velocities.
/// Deterministic: state depends only on `SimTime`.
pub struct LearningModel {
    pub params: LearningParams,
    earth_orbit: CircularElements,
    moon_orbit: CircularElements,
}

impl LearningModel {
    pub fn new(params: LearningParams) -> Self {
        // Moon's initial angle in its orbital plane = mean longitude − ascending node longitude.
        let moon_theta0 = MOON_MEAN_LONGITUDE_J2000_RAD - MOON_ASCENDING_NODE_J2000_RAD;

        let earth_orbit = CircularElements {
            radius_m: EARTH_SEMI_MAJOR_AXIS_M,
            period_s: EARTH_SIDEREAL_YEAR_S,
            omega_rad: 0.0,         // Earth orbit IS the ecliptic reference plane
            inclination_rad: 0.0,
            theta0_rad: EARTH_MEAN_LONGITUDE_J2000_RAD,
            epoch: SimTime::EPOCH,
        };

        let moon_orbit = CircularElements {
            radius_m: MOON_SEMI_MAJOR_AXIS_M,
            period_s: MOON_SIDEREAL_PERIOD_S,
            omega_rad: MOON_ASCENDING_NODE_J2000_RAD,
            inclination_rad: params.moon_inclination_rad,
            theta0_rad: moon_theta0,
            epoch: SimTime::EPOCH,
        };

        Self { params, earth_orbit, moon_orbit }
    }

    pub fn with_defaults() -> Self {
        Self::new(LearningParams::default())
    }
}

impl AstronomyModel for LearningModel {
    fn evaluate(&self, time: SimTime) -> SimulationState {
        // ── Sun ──────────────────────────────────────────────────────────────
        let sun_rot = earth_rotation_params(SUN_OBLIQUITY_RAD, SUN_SIDEREAL_ROTATION_S);
        let sun_state = BodyState {
            id: BodyId::Sun,
            position_m: DVec3::ZERO,
            orientation: rotation_at(&sun_rot, time),
        };

        // ── Earth-Moon Barycentre (EMB) ───────────────────────────────────────
        // circular_position for Earth orbit (i=0) yields the EMB heliocentric position.
        let emb_pos = circular_position(&self.earth_orbit, time);

        // ── Moon (geocentric relative vector rho) ─────────────────────────────
        let moon_pos_rel = circular_position(&self.moon_orbit, time);

        // ── EMB split: r_Earth = r_EMB − μ·ρ,  r_Moon = r_EMB + (1−μ)·ρ ─────
        let earth_pos = emb_pos - moon_pos_rel * EARTH_MOON_MASS_RATIO;
        let moon_pos  = emb_pos + moon_pos_rel * (1.0 - EARTH_MOON_MASS_RATIO);

        let earth_rot = earth_rotation_params(self.params.earth_obliquity_rad, EARTH_SIDEREAL_DAY_S);
        let earth_state = BodyState {
            id: BodyId::Earth,
            position_m: earth_pos,
            orientation: rotation_at(&earth_rot, time),
        };

        // Moon's pole: perpendicular to its orbital plane.
        // Orbital plane normal = R_z(Ω) * R_x(i) * Z_orbital_plane
        use bevy::math::DMat3;
        let orbital_matrix = DMat3::from_rotation_z(self.moon_orbit.omega_rad)
            * DMat3::from_rotation_x(self.moon_orbit.inclination_rad);
        let moon_pole = orbital_matrix * DVec3::Z;

        let moon_theta0 = self.moon_orbit.theta0_rad;
        let moon_orientation = if self.params.moon_tidal_lock {
            // Geometric tidal lock: body +X always points toward Earth regardless of inclination.
            tidal_lock_orientation(moon_pos_rel, moon_pole)
        } else {
            let rot_params = crate::astronomy::rotation::axial::RotationParams {
                pole_ecliptic: moon_pole,
                sidereal_period_s: self.params.moon_free_rotation_period_s,
                prime_meridian0_rad: moon_theta0 + std::f64::consts::PI,
                epoch: SimTime::EPOCH,
            };
            rotation_at(&rot_params, time)
        };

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
            moon_omega_rad: self.moon_orbit.omega_rad,
            moon_arg_periapsis_rad: MOON_ARG_PERIAPSIS_RAD,
            emb_position_m: emb_pos,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astronomy::time::constants::MOON_SIDEREAL_PERIOD_S;

    fn model() -> LearningModel {
        LearningModel::with_defaults()
    }

    #[test]
    fn sun_always_at_origin() {
        let m = model();
        for days in [0.0, 100.0, 365.0, -30.0] {
            let state = m.evaluate(SimTime::from_days(days));
            assert_eq!(state.sun.position_m, DVec3::ZERO);
        }
    }

    #[test]
    fn emb_orbits_sun_at_correct_radius() {
        // The EMB (not Earth's geometric centre) follows the circular orbit exactly.
        let m = model();
        let tol = EARTH_SEMI_MAJOR_AXIS_M * 1e-10;
        for days in [0.0, 91.0, 182.0, 273.0] {
            let state = m.evaluate(SimTime::from_days(days));
            let r = state.emb_position_m.length();
            assert!(
                (r - EARTH_SEMI_MAJOR_AXIS_M).abs() < tol,
                "day {days}: EMB r = {r}, expected {EARTH_SEMI_MAJOR_AXIS_M}"
            );
        }
    }

    #[test]
    fn mp1_a9_learning_model_emb_split_parity() {
        // Learning model must satisfy the same mass-ratio split as the Realistic model.
        let m = model();
        for days in [0.0_f64, 7.0, 14.0, 21.0] {
            let s = m.evaluate(SimTime::from_days(days));
            let earth_to_emb  = (s.emb_position_m - s.earth.position_m).length();
            let earth_to_moon = (s.moon.position_m - s.earth.position_m).length();
            let ratio = earth_to_emb / earth_to_moon;
            assert!(
                (ratio - EARTH_MOON_MASS_RATIO).abs() < 1e-6,
                "day {days}: Learning EMB ratio = {ratio:.8}, expected {EARTH_MOON_MASS_RATIO:.8}"
            );
        }
    }

    #[test]
    fn moon_distance_from_earth_is_correct() {
        let m = model();
        let tol = MOON_SEMI_MAJOR_AXIS_M * 1e-10;
        for days in [0.0, 7.0, 14.0, 21.0] {
            let state = m.evaluate(SimTime::from_days(days));
            let d = (state.moon.position_m - state.earth.position_m).length();
            assert!(
                (d - MOON_SEMI_MAJOR_AXIS_M).abs() < tol,
                "day {days}: d = {d}"
            );
        }
    }

    #[test]
    fn tidal_lock_same_face_always_points_toward_earth() {
        let m = model();
        // Body +X in Moon's orientation should point toward Earth at every orbital position.
        for theta_frac in [0.0_f64, 0.25, 0.5, 0.75] {
            let t = SimTime::from_seconds(MOON_SIDEREAL_PERIOD_S * theta_frac);
            let state = m.evaluate(t);
            let moon_pos = state.moon.position_m;
            let earth_pos = state.earth.position_m;

            let toward_earth = (earth_pos - moon_pos).normalize();
            let moon_facing = state.moon.orientation * DVec3::X;

            let dot = toward_earth.dot(moon_facing);
            assert!(
                (dot - 1.0).abs() < 1e-6,
                "theta_frac={theta_frac}: dot={dot} (face not toward Earth)"
            );
        }
    }

    #[test]
    fn disabling_tidal_lock_breaks_same_face() {
        let mut params = LearningParams::default();
        params.moon_tidal_lock = false;
        params.moon_free_rotation_period_s = MOON_SIDEREAL_PERIOD_S * 0.7; // different rate
        let m = LearningModel::new(params);

        let mut same_face_count = 0;
        for theta_frac in [0.1_f64, 0.3, 0.6, 0.9] {
            let t = SimTime::from_seconds(MOON_SIDEREAL_PERIOD_S * theta_frac);
            let state = m.evaluate(t);
            let toward_earth =
                (state.earth.position_m - state.moon.position_m).normalize();
            let moon_facing = state.moon.orientation * DVec3::X;
            if (toward_earth.dot(moon_facing) - 1.0).abs() < 0.01 {
                same_face_count += 1;
            }
        }
        // With a different rotation rate, the same face should NOT consistently face Earth.
        assert!(same_face_count < 4, "same face count = {same_face_count}");
    }

    #[test]
    fn sidereal_day_returns_earth_to_same_inertial_orientation() {
        let m = model();
        let q0 = m.evaluate(SimTime::EPOCH).earth.orientation;
        let q1 = m.evaluate(SimTime::from_seconds(EARTH_SIDEREAL_DAY_S)).earth.orientation;
        assert!((q0.dot(q1).abs() - 1.0).abs() < 1e-10);
    }

    #[test]
    fn solar_day_longer_than_sidereal_day() {
        // After one sidereal day, Earth has moved in orbit, so the Sun is not yet overhead again.
        let m = model();

        let state0 = m.evaluate(SimTime::EPOCH);
        let state1 = m.evaluate(SimTime::from_seconds(EARTH_SIDEREAL_DAY_S));

        // Sun direction in ecliptic at t=0 and t=sidereal_day
        let sun_dir0 = -state0.earth.position_m.normalize();
        let sun_dir1 = -state1.earth.position_m.normalize();

        // These should differ (Earth has moved in its orbit)
        let orbit_angle_change = sun_dir0.dot(sun_dir1).acos();
        // One sidereal day ≈ 360°/365.25 ≈ 0.9856° of orbital motion
        let expected_orbit_deg = 360.0 / 365.25636;
        assert!(
            (orbit_angle_change.to_degrees() - expected_orbit_deg).abs() < 0.01,
            "orbit_angle_change = {}°",
            orbit_angle_change.to_degrees()
        );
    }
}
