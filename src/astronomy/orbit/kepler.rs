use std::f64::consts::{PI, TAU};

use bevy::math::DVec3;

use crate::astronomy::coordinates::orbital_to_ecliptic_kepler;
use crate::astronomy::orbit::elements::KeplerianElements;
use crate::astronomy::time::SimTime;

/// Solve Kepler's equation M = E − e·sin(E) for eccentric anomaly E using Newton-Raphson.
///
/// Handles all eccentricities 0 ≤ e < 1 (elliptical orbits).
/// Converges to machine precision in ≤ 10 iterations for typical solar-system eccentricities.
pub fn solve_kepler(mean_anomaly: f64, eccentricity: f64) -> f64 {
    // Wrap mean anomaly to [0, 2π) for a clean initial guess.
    let m = mean_anomaly.rem_euclid(TAU);

    // Good initial estimate (Danby's first-order approximation).
    let mut e = if eccentricity < 0.8 {
        m
    } else {
        PI
    };

    // Newton-Raphson iteration: E_{n+1} = E_n − f(E_n)/f'(E_n)
    // f(E) = E − e·sin(E) − M,   f'(E) = 1 − e·cos(E)
    for _ in 0..50 {
        let f = e - eccentricity * e.sin() - m;
        let fp = 1.0 - eccentricity * e.cos();
        let delta = f / fp;
        e -= delta;
        if delta.abs() < 1e-12 {
            break;
        }
    }
    e
}

/// Convert eccentric anomaly E to true anomaly ν.
///
/// ν = 2 · atan( sqrt((1+e)/(1−e)) · tan(E/2) )
pub fn eccentric_to_true_anomaly(e_anom: f64, eccentricity: f64) -> f64 {
    2.0 * (((1.0 + eccentricity) / (1.0 - eccentricity)).sqrt() * (e_anom * 0.5).tan()).atan()
}

/// Position in the ecliptic frame (metres) for a Keplerian orbit at time `t`.
///
/// Algorithm:
/// 1. Compute mean anomaly M = M₀ + 2π(t − t₀)/T
/// 2. Solve Kepler's equation for eccentric anomaly E
/// 3. Convert E → true anomaly ν
/// 4. Compute radius r = a(1 − e·cos E)
/// 5. Form orbital-plane position (r·cos ν, r·sin ν, 0)
/// 6. Rotate into ecliptic frame via R_z(Ω)·R_x(i)·R_z(ω)
pub fn keplerian_position(elements: &KeplerianElements, t: SimTime) -> DVec3 {
    let dt = t.seconds - elements.epoch.seconds;
    let mean_motion = TAU / elements.period_s;
    let mean_anomaly = elements.mean_anomaly0_rad + mean_motion * dt;

    let ecc_anom = solve_kepler(mean_anomaly, elements.eccentricity);
    let true_anom = eccentric_to_true_anomaly(ecc_anom, elements.eccentricity);

    let radius = elements.semi_major_axis_m * (1.0 - elements.eccentricity * ecc_anom.cos());

    let pos_orbital = DVec3::new(radius * true_anom.cos(), radius * true_anom.sin(), 0.0);

    orbital_to_ecliptic_kepler(
        pos_orbital,
        elements.omega_rad,
        elements.inclination_rad,
        elements.arg_periapsis_rad,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astronomy::time::constants::{
        AU_M, EARTH_ARG_PERIAPSIS_RAD, EARTH_ECCENTRICITY, EARTH_MEAN_ANOMALY_J2000_RAD,
        EARTH_SEMI_MAJOR_AXIS_M, EARTH_SIDEREAL_YEAR_S, MOON_ECCENTRICITY,
    };

    /// Tolerance for Kepler residual checks (radians).
    const KEPLER_TOL: f64 = 1e-11;

    #[test]
    fn kepler_zero_eccentricity_gives_m_equals_e() {
        for m_deg in [0.0_f64, 30.0, 90.0, 180.0, 270.0, 359.9] {
            let m = m_deg.to_radians();
            let e = solve_kepler(m, 0.0);
            // With e=0: E = M exactly.
            assert!(
                (e.rem_euclid(TAU) - m.rem_euclid(TAU)).abs() < KEPLER_TOL,
                "m={m_deg}°: E={e}, expected {m}"
            );
        }
    }

    #[test]
    fn kepler_converges_for_earth_eccentricity() {
        let ecc = EARTH_ECCENTRICITY;
        // 12 evenly-spaced mean anomaly samples.
        for k in 0..12_u32 {
            let m = (k as f64) * TAU / 12.0;
            let e_anom = solve_kepler(m, ecc);
            // Verify Kepler's equation: M = E − e·sin(E)
            let residual = (e_anom - ecc * e_anom.sin() - m.rem_euclid(TAU)).abs();
            assert!(
                residual < KEPLER_TOL,
                "Earth k={k}: residual={residual:e}"
            );
        }
    }

    #[test]
    fn kepler_converges_for_moon_eccentricity() {
        let ecc = MOON_ECCENTRICITY;
        for k in 0..12_u32 {
            let m = (k as f64) * TAU / 12.0;
            let e_anom = solve_kepler(m, ecc);
            let residual = (e_anom - ecc * e_anom.sin() - m.rem_euclid(TAU)).abs();
            assert!(
                residual < KEPLER_TOL,
                "Moon k={k}: residual={residual:e}"
            );
        }
    }

    #[test]
    fn true_anomaly_at_periapsis_is_zero() {
        // E = 0 → ν = 0 for any eccentricity.
        for ecc in [0.0, 0.01, 0.0549, 0.0167, 0.5] {
            let nu = eccentric_to_true_anomaly(0.0, ecc);
            assert!(
                nu.abs() < 1e-14,
                "ecc={ecc}: nu={nu}"
            );
        }
    }

    #[test]
    fn true_anomaly_at_apoapsis_is_pi() {
        // E = π → ν = π for any eccentricity (apoapsis).
        for ecc in [0.0, 0.01, 0.0549, 0.0167, 0.5] {
            let nu = eccentric_to_true_anomaly(PI, ecc);
            // tan(π/2) is ±∞; atan returns ±π/2; 2·atan(…) = ±π
            assert!(
                (nu.abs() - PI).abs() < 1e-12,
                "ecc={ecc}: nu={nu}"
            );
        }
    }

    #[test]
    fn keplerian_full_period_returns_to_start() {
        let elements = KeplerianElements {
            semi_major_axis_m: EARTH_SEMI_MAJOR_AXIS_M,
            eccentricity: EARTH_ECCENTRICITY,
            inclination_rad: 0.0,
            omega_rad: 0.0,
            arg_periapsis_rad: EARTH_ARG_PERIAPSIS_RAD,
            mean_anomaly0_rad: EARTH_MEAN_ANOMALY_J2000_RAD,
            epoch: SimTime::EPOCH,
            period_s: EARTH_SIDEREAL_YEAR_S,
        };

        let t0 = SimTime::EPOCH;
        let t1 = SimTime::from_seconds(EARTH_SIDEREAL_YEAR_S);

        let p0 = keplerian_position(&elements, t0);
        let p1 = keplerian_position(&elements, t1);

        let dist = (p1 - p0).length();
        let tol = AU_M * 1e-10;
        assert!(
            dist < tol,
            "Full-period displacement = {dist:.3e} m (tol {tol:.3e})"
        );
    }
}
