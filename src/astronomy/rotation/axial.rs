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
}
