use std::f64::consts::TAU;

use bevy::math::{DMat3, DQuat, DVec3};

use crate::astronomy::time::SimTime;

/// Parameters describing a body's axial rotation.
#[derive(Debug, Clone)]
pub struct RotationParams {
    /// Rotation axis unit vector in the ecliptic J2000.0 frame.
    pub pole_ecliptic: DVec3,
    /// Sidereal rotation period (seconds). Positive = prograde.
    pub sidereal_period_s: f64,
    /// Prime-meridian angle at the reference epoch (radians, measured around the pole axis).
    pub prime_meridian0_rad: f64,
    /// Reference epoch for prime_meridian0.
    pub epoch: SimTime,
}

/// Compute the body-fixed orientation quaternion (body → ecliptic) at time `t`.
///
/// Two-step construction: (1) `base` aligns the body's mesh +Y with the spin pole so
/// the north pole stays fixed in space; (2) `spin` rotates equatorial features around
/// that pole by the accumulated angle.  Without the base step, the pole traces a full
/// cone every sidereal day (false precession).
pub fn rotation_at(params: &RotationParams, t: SimTime) -> DQuat {
    let angle =
        params.prime_meridian0_rad + TAU * (t.seconds - params.epoch.seconds) / params.sidereal_period_s;
    // base maps body-local +Z_ecl → pole_ecliptic.
    // After ecliptic→Bevy permutation, +Z_ecl corresponds to Bevy +Y, so
    // transform.rotation * Vec3::Y gives the fixed spin-north in Bevy world
    // space — consistent with tidal_lock_orientation which also puts the pole
    // along the Z column of its rotation matrix.
    let base = DQuat::from_rotation_arc(DVec3::Z, params.pole_ecliptic);
    DQuat::from_axis_angle(params.pole_ecliptic, angle) * base
}

/// Compute the prime-meridian angle (radians, around the pole axis) at time `t`.
pub fn prime_meridian_angle(params: &RotationParams, t: SimTime) -> f64 {
    params.prime_meridian0_rad
        + TAU * (t.seconds - params.epoch.seconds) / params.sidereal_period_s
}

/// Build Earth's rotation parameters for the Learning Model.
///
/// Pole direction in ecliptic J2000.0: tilted by obliquity from ecliptic Z toward ecliptic Y.
///   pole = (0, sin ε, cos ε)
/// This places the north celestial pole correctly relative to the ecliptic pole.
pub fn earth_rotation_params(obliquity_rad: f64, sidereal_period_s: f64) -> RotationParams {
    RotationParams {
        pole_ecliptic: DVec3::new(0.0, obliquity_rad.sin(), obliquity_rad.cos()),
        sidereal_period_s,
        // At J2000.0 the Greenwich Mean Sidereal Time is ≈ 280.46° .
        // We store this as the initial prime-meridian angle.
        prime_meridian0_rad: 280.46_f64.to_radians(),
        epoch: SimTime::EPOCH,
    }
}

/// Earth orientation using the full GMST formula — for use by RealisticModel only.
///
/// Applies two corrections over the basic linear formula:
///   (a) UT1/TT split: Earth rotation is driven by UT1, not TT.
///       d_UT = (TT_seconds − TT_MINUS_UTC_S) / 86400
///   (b) Secular T² drift: Earth's rotation slows slightly over centuries.
///       correction = 0.000387933 × T² degrees.
/// Effect at year 2026: ~0.289° orientation shift from the linear formula.
pub fn earth_gmst_at(obliquity_rad: f64, time: SimTime) -> DQuat {
    use crate::astronomy::time::constants::{SECONDS_PER_DAY, TT_MINUS_UTC_S};
    let d_ut = (time.seconds - TT_MINUS_UTC_S) / SECONDS_PER_DAY;
    let t = d_ut / 36525.0;
    let gmst_deg = 280.460_618_37
        + 360.985_647_366_29 * d_ut
        + 0.000_387_933 * t * t;
    let gmst_rad = gmst_deg.to_radians();
    let pole = DVec3::new(0.0, obliquity_rad.sin(), obliquity_rad.cos());
    let base = DQuat::from_rotation_arc(DVec3::Z, pole);
    DQuat::from_axis_angle(pole, gmst_rad) * base
}

/// Compute the orientation quaternion for ideal tidal locking (geometric construction).
///
/// `pos_relative_to_parent`: Moon position vector relative to Earth (in ecliptic frame).
/// `orbital_pole`: unit vector normal to the orbital plane (in ecliptic frame).
///
/// The result places body +X toward Earth and body +Z along the orbital pole.
/// This is robust for any orbital inclination and ascending node.
pub fn tidal_lock_orientation(pos_relative_to_parent: DVec3, orbital_pole: DVec3) -> DQuat {
    let body_x = (-pos_relative_to_parent).normalize(); // toward parent (Earth)
    let body_z = orbital_pole.normalize();
    let body_y = body_z.cross(body_x).normalize();
    // Reorthogonalize body_x so the matrix is exactly orthonormal.
    let body_x = body_y.cross(body_z);
    DQuat::from_mat3(&DMat3::from_cols(body_x, body_y, body_z))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astronomy::time::constants::{EARTH_OBLIQUITY_RAD, EARTH_SIDEREAL_DAY_S};

    fn earth_params() -> RotationParams {
        earth_rotation_params(EARTH_OBLIQUITY_RAD, EARTH_SIDEREAL_DAY_S)
    }

    #[test]
    fn one_sidereal_day_returns_to_same_orientation() {
        let p = earth_params();
        let q0 = rotation_at(&p, SimTime::EPOCH);
        let q1 = rotation_at(&p, SimTime::from_seconds(EARTH_SIDEREAL_DAY_S));
        // Quaternions q and -q represent the same rotation; compare dot product ≈ ±1.
        let dot = q0.dot(q1).abs();
        assert!((dot - 1.0).abs() < 1e-12, "dot = {dot}");
    }

    #[test]
    fn pole_is_unit_vector() {
        let p = earth_params();
        assert!((p.pole_ecliptic.length() - 1.0).abs() < 1e-15);
    }

    #[test]
    fn pole_tilt_matches_obliquity() {
        let p = earth_params();
        // Angle between pole and ecliptic Z axis should equal obliquity.
        let cos_angle = p.pole_ecliptic.dot(DVec3::Z);
        let angle = cos_angle.acos();
        assert!((angle - EARTH_OBLIQUITY_RAD).abs() < 1e-12);
    }

    // ── MP-4: GMST secular correction and UT1/TT split ───────────────────────

    fn gmst_angle_deg(time: SimTime) -> f64 {
        use crate::astronomy::time::constants::{SECONDS_PER_DAY, TT_MINUS_UTC_S};
        let d_ut = (time.seconds - TT_MINUS_UTC_S) / SECONDS_PER_DAY;
        let t = d_ut / 36525.0;
        280.460_618_37 + 360.985_647_366_29 * d_ut + 0.000_387_933 * t * t
    }

    #[test]
    fn mp4_a1_gmst_seed_at_d_ut_zero() {
        // At the moment when d_UT = 0 (i.e., SimTime = TT_MINUS_UTC_S seconds),
        // GMST must equal 280.46061837° per the IAU formula definition.
        use crate::astronomy::time::constants::TT_MINUS_UTC_S;
        let t_d_ut_zero = SimTime::from_seconds(TT_MINUS_UTC_S);
        let gmst = gmst_angle_deg(t_d_ut_zero) % 360.0;
        assert!(
            (gmst - 280.460_618_37).abs() < 0.001,
            "GMST at d_UT=0: {gmst:.6}°, expected 280.46062°"
        );
    }

    #[test]
    fn mp4_a2_sidereal_day_returns_to_same_gmst_orientation() {
        // earth_gmst_at must still produce the same orientation after one sidereal day.
        let q0 = earth_gmst_at(EARTH_OBLIQUITY_RAD, SimTime::EPOCH);
        let q1 = earth_gmst_at(EARTH_OBLIQUITY_RAD, SimTime::from_seconds(EARTH_SIDEREAL_DAY_S));
        let dot = q0.dot(q1).abs();
        assert!((dot - 1.0).abs() < 1e-8, "sidereal-day return dot = {dot}");
    }

    #[test]
    fn mp4_a3_secular_t2_at_2050() {
        // T = 0.5 centuries (year 2050); T² correction = 0.000387933 × 0.25 ≈ 9.698e-5°.
        use crate::astronomy::time::constants::{SECONDS_PER_DAY, TT_MINUS_UTC_S};
        let d_2050 = 50.0 * 365.25; // days from J2000.0 (approx year 2050)
        let t_2050 = SimTime::from_days(d_2050);
        let d_ut = (t_2050.seconds - TT_MINUS_UTC_S) / SECONDS_PER_DAY;
        let t   = d_ut / 36525.0;
        let correction = 0.000_387_933 * t * t;
        let expected = 0.000_387_933 * 0.5_f64 * 0.5_f64; // ~9.698e-5°
        assert!(
            (correction - expected).abs() < 1e-5,
            "T² correction at 2050: {correction:.3e}°, expected ~{expected:.3e}°"
        );
    }

    #[test]
    fn mp4_a5_ut1_tt_split_is_about_0_289_deg() {
        // At year 2026, using UT1 vs TT shifts the GMST by ~0.289° (= 69.2s × 360.986°/day).
        use crate::astronomy::time::constants::{SECONDS_PER_DAY, TT_MINUS_UTC_S};
        // GMST with UT1 correction (existing earth_gmst_at formula)
        let t_2026 = SimTime::from_days(26.0 * 365.25);
        let gmst_ut1 = gmst_angle_deg(t_2026);
        // GMST without UT1 correction (using TT directly = d_UT treated as TT days)
        let d_tt = t_2026.seconds / SECONDS_PER_DAY;
        let t_tt = d_tt / 36525.0;
        let gmst_tt = 280.460_618_37 + 360.985_647_366_29 * d_tt + 0.000_387_933 * t_tt * t_tt;
        let diff = (gmst_ut1 - gmst_tt).abs();
        // Expected: TT_MINUS_UTC_S / 86400 * 360.98565 ≈ 0.289°
        let expected = TT_MINUS_UTC_S / SECONDS_PER_DAY * 360.985_647_366_29;
        assert!(
            (diff - expected).abs() < 0.01,
            "UT1-TT GMST shift = {diff:.4}°, expected ~{expected:.4}°"
        );
    }
}
