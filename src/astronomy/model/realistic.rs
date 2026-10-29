use bevy::math::{DQuat, DVec3};

use crate::astronomy::{
    model::body_state::{AstronomyModel, BodyId, BodyState, SimulationState},
    orbit::{
        eccentric_to_true_anomaly, keplerian_position, lunar_position_meeus, lunar_series_args,
        solve_kepler, KeplerianElements,
    },
    rotation::{earth_rotation_params, rotation_at, tidal_lock_orientation},
    time::{
        constants::{
            EARTH_ARG_PERIAPSIS_RAD, EARTH_ECCENTRICITY, EARTH_MEAN_ANOMALY_J2000_RAD,
            EARTH_MOON_MASS_RATIO, EARTH_OBLIQUITY_RAD, EARTH_SEMI_MAJOR_AXIS_M,
            EARTH_SIDEREAL_DAY_S, EARTH_SIDEREAL_YEAR_S, MOON_ANOMALISTIC_PERIOD_S,
            MOON_ARG_PERIAPSIS_RAD, MOON_ASCENDING_NODE_J2000_RAD, MOON_ECCENTRICITY,
            MOON_INCLINATION_RAD, MOON_MEAN_ANOMALY_J2000_RAD,
            MOON_NODE_REGRESSION_RATE_DEG_PER_DAY, MOON_PERIGEE_PRECESSION_RATE_DEG_PER_DAY,
            MOON_SEMI_MAJOR_AXIS_M, SECONDS_PER_DAY, SUN_OBLIQUITY_RAD, SUN_SIDEREAL_ROTATION_S,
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

/// Moon spin-axis tilt to the ecliptic pole (Cassini state, IAU WGCCRE 2015).
/// The spin pole sits 1.543° from the ecliptic pole, on the OPPOSITE horizontal
/// side from the orbital pole (5.145°). Together they satisfy Cassini's third law:
/// ecliptic pole, spin pole, and orbital pole are always coplanar.
const CASSINI_SPIN_TILT_RAD: f64 = 1.543 * std::f64::consts::PI / 180.0;

/// Compute the Moon's Cassini spin pole in the ecliptic J2000.0 frame.
///
/// p_M = (−sin I · sin Ω,  sin I · cos Ω,  cos I)
///
/// Signs are opposite to the orbital pole formula, placing the spin pole on the
/// complementary side of the ecliptic pole from the orbital node direction.
fn cassini_spin_pole(omega_m_rad: f64) -> DVec3 {
    DVec3::new(
        -CASSINI_SPIN_TILT_RAD.sin() * omega_m_rad.sin(),
         CASSINI_SPIN_TILT_RAD.sin() * omega_m_rad.cos(),
         CASSINI_SPIN_TILT_RAD.cos(),
    ).normalize()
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

        // ── Earth-Moon Barycentre (EMB) ───────────────────────────────────────
        // keplerian_position for Earth (i = 0) yields the EMB heliocentric position,
        // which lies exactly in the ecliptic plane (z = 0) at all times.
        let mut earth_elems = earth_elements();
        earth_elems.eccentricity = self.params.earth_eccentricity;
        let emb_pos = keplerian_position(&earth_elems, time);

        // ── Moon (geocentric relative vector rho) — Meeus Chapter 47 series ────
        // moon_elements is still computed for omega_rad / arg_periapsis_rad (used by
        // SimulationState overlay fields and by the libration block below).
        let mut moon_elements = moon_elements(time);
        moon_elements.inclination_rad = self.params.moon_inclination_rad;
        let moon_pos_rel = lunar_position_meeus(time);

        // ── EMB split: r_Earth = r_EMB − μ·ρ,  r_Moon = r_EMB + (1−μ)·ρ ─────
        // Earth's centre weaves ±4671 km in-plane and ±419 km vertically.
        // Moon's centre weaves on the opposite side: ±379 729 km / ±34 053 km.
        let earth_pos = emb_pos - moon_pos_rel * EARTH_MOON_MASS_RATIO;
        let moon_pos  = emb_pos + moon_pos_rel * (1.0 - EARTH_MOON_MASS_RATIO);

        let earth_rot = earth_rotation_params(self.params.earth_obliquity_rad, EARTH_SIDEREAL_DAY_S);
        let earth_state = BodyState {
            id: BodyId::Earth,
            position_m: earth_pos,
            orientation: rotation_at(&earth_rot, time),
        };

        // Orbital pole: perpendicular to the orbital plane, guarantees body-X stays
        // exactly toward Earth after tidal_lock_orientation's reorthogonalisation.
        let orbital_pole = orbital_pole_from_elements(&moon_elements);
        // Cassini spin pole: the physical spin axis (1.543° from ecliptic north,
        // opposite side from the orbital pole). Used only for libration rotation axes.
        let spin_pole = cassini_spin_pole(moon_elements.omega_rad);

        let mut moon_orientation = tidal_lock_orientation(moon_pos_rel, orbital_pole);

        if self.params.libration {
            // Use the Meeus M' (Moon mean anomaly) for consistency with the series position.
            let deg_to_rad = std::f64::consts::PI / 180.0;
            let meeus_args = lunar_series_args(time);
            let mean_anom  = meeus_args.m_prime * deg_to_rad;
            let ecc_anom   = solve_kepler(mean_anom, moon_elements.eccentricity);
            let true_anom  = eccentric_to_true_anomaly(ecc_anom, moon_elements.eccentricity);

            // Longitude libration (equation of centre, 1st order): ±6.3° peak.
            let delta_lon = 2.0 * moon_elements.eccentricity * mean_anom.sin();

            // Latitude libration (equatorial tilt from orbital plane): ±6.7° peak.
            let arg_lat   = moon_elements.arg_periapsis_rad + true_anom;
            let delta_lat = MOON_EQUATOR_TO_ORBIT_RAD * arg_lat.sin();

            // Longitude: rock east/west around the Cassini spin pole.
            let lon_rot = DQuat::from_axis_angle(spin_pole, delta_lon);

            // Latitude: rock north/south around the east direction (relative to spin pole).
            let toward_earth = (-moon_pos_rel).normalize();
            let east = spin_pole.cross(toward_earth);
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
            emb_position_m: emb_pos,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astronomy::{
        eclipse::{compute_eclipse, EclipseKind},
        orbit::lunar_series_args,
    };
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
    fn emb_orbit_radius_within_ellipse_bounds() {
        let m = model();
        // EMB follows the Keplerian ellipse exactly; Earth's centre wobbles ±4671 km around it.
        let a = EARTH_SEMI_MAJOR_AXIS_M;
        let e = EARTH_ECCENTRICITY;
        let r_min = a * (1.0 - e);
        let r_max = a * (1.0 + e);

        for days in [0.0_f64, 91.0, 182.0, 273.0] {
            let state = m.evaluate(SimTime::from_days(days));
            let r = state.emb_position_m.length();
            assert!(
                r >= r_min * (1.0 - 1e-9) && r <= r_max * (1.0 + 1e-9),
                "day {days}: EMB r = {r:.3e}, expected [{r_min:.3e}, {r_max:.3e}]"
            );
        }
    }

    #[test]
    fn emb_full_period_returns_to_start() {
        let m = model();
        let p0 = m.evaluate(SimTime::EPOCH).emb_position_m;
        let p1 = m.evaluate(SimTime::from_seconds(EARTH_SIDEREAL_YEAR_S)).emb_position_m;
        let dist = (p1 - p0).length();
        let tol = AU_M * 1e-10;
        assert!(dist < tol, "Full-year EMB displacement = {dist:.3e} m");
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
            // Tolerance 1e-5 (~2 arcsec): Meeus series introduces slightly more
            // numerical variation in the position direction than the Keplerian path.
            assert!(
                (dot - 1.0).abs() < 1e-5,
                "day={days}: dot={dot} (face not toward Earth)"
            );
        }
    }

    // ── MP-1: EMB split validation (A1–A10) ──────────────────────────────────

    fn sample_times_one_month() -> Vec<SimTime> {
        (0..15).map(|i| SimTime::from_days(i as f64 * 2.0)).collect()
    }

    #[test]
    fn mp1_a1_earth_emb_distance_ratio_equals_mu() {
        let m = model();
        for t in sample_times_one_month() {
            let s = m.evaluate(t);
            let earth_to_emb = (s.emb_position_m - s.earth.position_m).length();
            let earth_to_moon = (s.moon.position_m - s.earth.position_m).length();
            let ratio = earth_to_emb / earth_to_moon;
            assert!(
                (ratio - EARTH_MOON_MASS_RATIO).abs() < 1e-6,
                "t={:.1}d: |Earth→EMB|/|Earth→Moon| = {ratio:.8}, expected {EARTH_MOON_MASS_RATIO:.8}",
                t.seconds / 86400.0
            );
        }
    }

    #[test]
    fn mp1_a2_moon_emb_distance_ratio_equals_one_minus_mu() {
        let m = model();
        let expected = 1.0 - EARTH_MOON_MASS_RATIO;
        for t in sample_times_one_month() {
            let s = m.evaluate(t);
            let moon_to_emb = (s.emb_position_m - s.moon.position_m).length();
            let earth_to_moon = (s.moon.position_m - s.earth.position_m).length();
            let ratio = moon_to_emb / earth_to_moon;
            assert!(
                (ratio - expected).abs() < 1e-6,
                "t={:.1}d: |Moon→EMB|/|Earth→Moon| = {ratio:.8}, expected {expected:.8}",
                t.seconds / 86400.0
            );
        }
    }

    #[test]
    fn mp1_a3_earth_emb_moon_are_collinear() {
        let m = model();
        for t in sample_times_one_month() {
            let s = m.evaluate(t);
            let rho = s.moon.position_m - s.earth.position_m;
            let to_emb = s.emb_position_m - s.earth.position_m;
            let dot = rho.normalize().dot(to_emb.normalize());
            assert!(
                dot > 0.999_999_9,
                "t={:.1}d: Earth/EMB/Moon collinearity dot = {dot:.9}",
                t.seconds / 86400.0
            );
        }
    }

    #[test]
    fn mp1_a4_emb_stays_in_ecliptic_plane() {
        let m = model();
        for t in sample_times_one_month() {
            let s = m.evaluate(t);
            assert!(
                s.emb_position_m.z.abs() < 1.0,
                "t={:.1}d: EMB z = {:.3e} m (should be 0)",
                t.seconds / 86400.0,
                s.emb_position_m.z
            );
        }
    }

    #[test]
    fn mp1_a5_earth_and_moon_z_are_opposite_sign() {
        let m = model();
        // At node crossings both z values pass through ~zero simultaneously, so we
        // sample away from nodes (days 3–24 in steps of 3, avoiding day 0 and ~13.66d).
        for days in [3.0_f64, 6.0, 9.0, 16.0, 19.0, 22.0] {
            let s = m.evaluate(SimTime::from_days(days));
            let ez = s.earth.position_m.z;
            let mz = s.moon.position_m.z;
            // Skip if both are near zero (node crossing)
            if ez.abs() < 1e6 && mz.abs() < 1e6 {
                continue;
            }
            assert!(
                ez * mz < 0.0,
                "day={days}: earth_z={ez:.3e}, moon_z={mz:.3e} — expected opposite signs"
            );
        }
    }

    #[test]
    fn mp1_a6_earth_z_amplitude_in_expected_range() {
        let m = model();
        let max_z: f64 = sample_times_one_month()
            .iter()
            .map(|&t| m.evaluate(t).earth.position_m.z.abs())
            .fold(0.0_f64, f64::max);
        // Expected: ~419 km; allow 350–500 km
        assert!(
            max_z >= 350_000.0 && max_z <= 500_000.0,
            "Earth z-amplitude = {:.1} km (expected 350–500 km)", max_z / 1000.0
        );
    }

    #[test]
    fn mp1_a7_moon_z_amplitude_in_expected_range() {
        let m = model();
        let max_z: f64 = sample_times_one_month()
            .iter()
            .map(|&t| m.evaluate(t).moon.position_m.z.abs())
            .fold(0.0_f64, f64::max);
        // Expected: ~34 053 km; allow 30 000–38 000 km
        assert!(
            max_z >= 30_000_000.0 && max_z <= 38_000_000.0,
            "Moon z-amplitude = {:.1} km (expected 30 000–38 000 km)", max_z / 1000.0
        );
    }

    #[test]
    fn mp1_a8_emb_keplerian_bounds_satisfied() {
        let m = model();
        let a = EARTH_SEMI_MAJOR_AXIS_M;
        let e = EARTH_ECCENTRICITY;
        let r_min = a * (1.0 - e);
        let r_max = a * (1.0 + e);
        for t in sample_times_one_month() {
            let r = m.evaluate(t).emb_position_m.length();
            assert!(
                r >= r_min * (1.0 - 1e-9) && r <= r_max * (1.0 + 1e-9),
                "t={:.1}d: EMB r={r:.3e}, bounds [{r_min:.3e}, {r_max:.3e}]",
                t.seconds / 86400.0
            );
        }
    }

    #[test]
    fn mp1_a10_node_crossing_both_z_near_zero() {
        // F₀ = L'₀ - Ω₀ = 218.316° - 125.044° = 93.272° at J2000.0.
        // Descending node (F=180°): advance 86.728° → t ≈ 6.58 d.
        // Ascending node (F=360°): advance 266.728° → t ≈ 20.23 d.
        // Sample 40 points in ±2 d windows around each expected crossing.
        let m = model();
        let found_crossing = |center_days: f64| -> bool {
            (0..40)
                .map(|i| center_days - 2.0 + i as f64 * 0.1)
                .any(|d| {
                    let s = m.evaluate(SimTime::from_days(d));
                    s.earth.position_m.z.abs() < 50_000.0
                })
        };
        assert!(found_crossing(6.58),  "No node crossing near t=6.58d (descending)");
        assert!(found_crossing(20.23), "No node crossing near t=20.23d (ascending)");
    }

    // ── MP-3: Cassini spin pole geometry (A1–A9) ─────────────────────────────

    #[test]
    fn mp3_a1_cassini_pole_is_unit_vector() {
        for omega_deg in [0.0_f64, 90.0, 125.044, 180.0, 270.0, 360.0] {
            let p = cassini_spin_pole(omega_deg.to_radians());
            assert!(
                (p.length() - 1.0).abs() < 1e-12,
                "omega={omega_deg}°: |p_M| = {}", p.length()
            );
        }
    }

    #[test]
    fn mp3_a2_cassini_tilt_from_ecliptic_pole_is_1_543_deg() {
        let ecliptic_z = DVec3::Z;
        for omega_deg in [0.0_f64, 90.0, 125.044, 180.0, 270.0] {
            let p = cassini_spin_pole(omega_deg.to_radians());
            let tilt_deg = p.dot(ecliptic_z).clamp(-1.0, 1.0).acos().to_degrees();
            assert!(
                (tilt_deg - 1.543).abs() < 0.001,
                "omega={omega_deg}°: tilt = {tilt_deg:.4}°, expected 1.543°"
            );
        }
    }

    #[test]
    fn mp3_a3_cassini_and_orbital_poles_have_opposite_xy_projections() {
        // p_M · n_M = cos(I+i) ≈ 0.993 (both near ecliptic north — plan A3 description
        // was incorrect). The correct "opposite sides" property: their XY projections
        // point in opposite horizontal directions, so p_M.x*n_M.x + p_M.y*n_M.y < 0.
        let i = MOON_INCLINATION_RAD;
        for omega_deg in [30.0_f64, 90.0, 125.044, 180.0, 240.0, 300.0] {
            let omega = omega_deg.to_radians();
            let p = cassini_spin_pole(omega);
            // Orbital pole: (sin Ω sin i, -cos Ω sin i, cos i)
            let n = DVec3::new(omega.sin() * i.sin(), -omega.cos() * i.sin(), i.cos());
            let xy_dot = p.x * n.x + p.y * n.y;
            assert!(
                xy_dot < 0.0,
                "omega={omega_deg}°: XY dot = {xy_dot:.6} (expected negative — opposite horizontal tilt)"
            );
        }
    }

    #[test]
    fn mp3_a4_cassini_coplanarity_triple_product_near_zero() {
        // Cassini's 3rd law: ecliptic pole Z, spin pole p_M, orbital pole n_M are coplanar.
        // Test: Z · (p_M × n_M) ≈ 0.
        let i = MOON_INCLINATION_RAD;
        for omega_deg in [0.0_f64, 90.0, 125.044, 180.0, 270.0] {
            let omega = omega_deg.to_radians();
            let p = cassini_spin_pole(omega);
            let n = DVec3::new(omega.sin() * i.sin(), -omega.cos() * i.sin(), i.cos());
            let triple = DVec3::Z.dot(p.cross(n));
            assert!(
                triple.abs() < 1e-6,
                "omega={omega_deg}°: Z·(p×n) = {triple:.2e} (expected ~0)"
            );
        }
    }

    #[test]
    fn mp3_a5_cassini_pole_completes_full_precession_cycle() {
        let one_nodal_cycle_days = 360.0 / MOON_NODE_REGRESSION_RATE_DEG_PER_DAY.abs();
        let p0 = cassini_spin_pole(moon_elements(SimTime::EPOCH).omega_rad);
        let p1 = cassini_spin_pole(moon_elements(SimTime::from_days(one_nodal_cycle_days)).omega_rad);
        let dot = p0.dot(p1);
        assert!((dot - 1.0).abs() < 1e-10, "Cassini pole drift after one nodal cycle: dot={dot}");
    }

    #[test]
    fn mp3_a6_cassini_pole_j2000_numerical_values() {
        // OMEGA_M at J2000.0 = 125.044° = 2.1826 rad (MOON_ASCENDING_NODE_J2000_RAD).
        let p = cassini_spin_pole(MOON_ASCENDING_NODE_J2000_RAD);
        assert!((p.x - (-0.02205)).abs() < 1e-4, "p_M.x = {:.5}, expected -0.02205", p.x);
        assert!((p.y - (-0.01544)).abs() < 1e-4, "p_M.y = {:.5}, expected -0.01544", p.y);
        assert!((p.z -   0.99964 ).abs() < 1e-4, "p_M.z = {:.5}, expected  0.99964", p.z);
    }

    #[test]
    fn mp3_a7_tidal_lock_still_maintained_with_cassini_pole() {
        // Tidal lock uses the orbital pole (not Cassini) for base orientation,
        // so the Earth-facing guarantee is preserved regardless of the Cassini change.
        let m = model(); // libration = false
        for days in [0.0_f64, 7.0, 14.0, 21.0] {
            let s = m.evaluate(SimTime::from_days(days));
            let toward_earth = (s.earth.position_m - s.moon.position_m).normalize();
            let moon_facing  = s.moon.orientation * DVec3::X;
            let dot = toward_earth.dot(moon_facing);
            assert!(
                (dot - 1.0).abs() < 1e-5,
                "day={days}: tidal lock dot={dot:.8} with Cassini spin pole (libration=false)"
            );
        }
    }

    // ── MP-2: B6 — series vs Keplerian longitude difference ──────────────────

    #[test]
    fn mp2_b6_series_differs_from_keplerian_by_at_least_1_deg() {
        let m = model();
        let mut max_diff_deg = 0.0_f64;
        for i in 0..30 {
            let t = SimTime::from_days(i as f64 * 365.25 / 29.0);
            let state = m.evaluate(t);
            // Series position (already in state.moon)
            let series_rho = state.moon.position_m - state.emb_position_m;
            let series_lon = series_rho.y.atan2(series_rho.x).to_degrees();

            // Keplerian position for the same time
            let mut mel = moon_elements(t);
            mel.inclination_rad = MOON_INCLINATION_RAD;
            let kepler_rho = keplerian_position(&mel, t);
            let kepler_lon = kepler_rho.y.atan2(kepler_rho.x).to_degrees();

            let diff = (series_lon - kepler_lon + 360.0).rem_euclid(360.0);
            let diff = if diff > 180.0 { 360.0 - diff } else { diff };
            max_diff_deg = max_diff_deg.max(diff);
        }
        assert!(
            max_diff_deg >= 1.0 && max_diff_deg <= 8.0,
            "max series-Keplerian longitude difference = {max_diff_deg:.3}° (expected 1°–8°)"
        );
    }

    // ── MP-2: C1–C3 — eclipse regression dates ───────────────────────────────
    // Scan a ±12 day window around each eclipse date in 30-min steps.
    // At least one step must return the expected eclipse kind.

    fn scan_eclipse(center_day: f64, expected: EclipseKind) -> bool {
        let m = RealisticModel::new(false);
        let step = 0.5 / 24.0; // 30 minutes in days
        let half_window = 12.0; // ±12 days
        let steps = (2.0 * half_window / step) as usize;
        (0..steps).any(|i| {
            let t = SimTime::from_days(center_day - half_window + i as f64 * step);
            let s = m.evaluate(t);
            let e = compute_eclipse(s.sun.position_m, s.earth.position_m, s.moon.position_m);
            e.kind == expected
        })
    }

    #[test]
    fn mp2_c1_lunar_total_eclipse_3_mar_2026() {
        // d ≈ 9557 from J2000.0 (3 March 2026)
        assert!(
            scan_eclipse(9557.0, EclipseKind::LunarTotal),
            "No LunarTotal eclipse found near 3-Mar-2026 (day 9557)"
        );
    }

    #[test]
    fn mp2_c2_solar_eclipse_12_aug_2026() {
        // d ≈ 9720 from J2000.0 (12 August 2026) — total or annular
        let day = 9720.0;
        let m = RealisticModel::new(false);
        let step = 0.5 / 24.0;
        let half_window = 12.0;
        let steps = (2.0 * half_window / step) as usize;
        let found = (0..steps).any(|i| {
            let t = SimTime::from_days(day - half_window + i as f64 * step);
            let s = m.evaluate(t);
            let e = compute_eclipse(s.sun.position_m, s.earth.position_m, s.moon.position_m);
            matches!(e.kind, EclipseKind::SolarTotal | EclipseKind::SolarAnnular)
        });
        assert!(found, "No SolarTotal or SolarAnnular eclipse found near 12-Aug-2026 (day 9720)");
    }

    #[test]
    fn mp2_c3_solar_total_eclipse_2_aug_2027() {
        // d ≈ 10075 from J2000.0 (2 August 2027)
        assert!(
            scan_eclipse(10075.0, EclipseKind::SolarTotal),
            "No SolarTotal eclipse found near 2-Aug-2027 (day 10075)"
        );
    }
}
