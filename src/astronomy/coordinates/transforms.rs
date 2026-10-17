use bevy::math::{DMat3, DVec3};

// Coordinate system convention used throughout the simulation:
//   Ecliptic J2000.0 frame
//     X  → vernal equinox direction
//     Y  → 90° ahead in ecliptic plane (toward northern summer solstice direction)
//     Z  → ecliptic north pole
//   Right-handed: X × Y = Z

/// Rotate a vector from ecliptic to equatorial coordinates.
/// Both frames share the X axis (vernal equinox).
/// Rotation by +obliquity around X transforms ecliptic → equatorial.
pub fn ecliptic_to_equatorial(v: DVec3, obliquity_rad: f64) -> DVec3 {
    DMat3::from_rotation_x(obliquity_rad) * v
}

/// Rotate a vector from equatorial to ecliptic coordinates.
pub fn equatorial_to_ecliptic(v: DVec3, obliquity_rad: f64) -> DVec3 {
    DMat3::from_rotation_x(-obliquity_rad) * v
}

/// Build the rotation matrix from an orbital plane to the ecliptic frame.
///
/// `omega_rad`: longitude of ascending node (measured in ecliptic from vernal equinox).
/// `inclination_rad`: inclination of orbital plane to ecliptic.
///
/// Position in orbital plane: `[r·cos θ, r·sin θ, 0]` where θ = 0 at ascending node.
/// Multiply by this matrix to get ecliptic position.
pub fn orbital_to_ecliptic_matrix(omega_rad: f64, inclination_rad: f64) -> DMat3 {
    DMat3::from_rotation_z(omega_rad) * DMat3::from_rotation_x(inclination_rad)
}

/// Apply the orbital → ecliptic rotation to a position vector.
pub fn orbital_to_ecliptic(pos_orbital: DVec3, omega_rad: f64, inclination_rad: f64) -> DVec3 {
    orbital_to_ecliptic_matrix(omega_rad, inclination_rad) * pos_orbital
}

/// Build the full orbital → ecliptic rotation matrix including argument of periapsis ω.
///
/// `omega_rad`: longitude of ascending node (Ω).
/// `inclination_rad`: inclination of the orbital plane to the ecliptic.
/// `arg_periapsis_rad`: argument of periapsis (ω).
///
/// R = R_z(Ω) · R_x(i) · R_z(ω)
///
/// Position in orbital plane: `(r·cos ν, r·sin ν, 0)` where ν is the true anomaly
/// measured from periapsis. Multiply by this matrix to get ecliptic position.
pub fn orbital_to_ecliptic_kepler_matrix(
    omega_rad: f64,
    inclination_rad: f64,
    arg_periapsis_rad: f64,
) -> DMat3 {
    DMat3::from_rotation_z(omega_rad)
        * DMat3::from_rotation_x(inclination_rad)
        * DMat3::from_rotation_z(arg_periapsis_rad)
}

/// Apply the full orbital → ecliptic Keplerian rotation to a position vector.
pub fn orbital_to_ecliptic_kepler(
    pos: DVec3,
    omega_rad: f64,
    inclination_rad: f64,
    arg_periapsis_rad: f64,
) -> DVec3 {
    orbital_to_ecliptic_kepler_matrix(omega_rad, inclination_rad, arg_periapsis_rad) * pos
}

/// Build a rotation matrix that takes the local horizon frame to the ecliptic frame,
/// given the observer's geocentric position unit vector (in ecliptic frame).
///
/// Local frame: Z_local = up (zenith), X_local = north, Y_local = east.
pub fn horizon_to_ecliptic_matrix(zenith_ecliptic: DVec3) -> DMat3 {
    let up = zenith_ecliptic.normalize();
    // North in ecliptic: project ecliptic Z (north ecliptic pole) onto the tangent plane,
    // then normalise.  If the observer is at a pole this degenerates; handle gracefully.
    let ecliptic_north = DVec3::Z;
    let north_candidate = ecliptic_north - ecliptic_north.dot(up) * up;
    let north = if north_candidate.length_squared() > 1e-20 {
        north_candidate.normalize()
    } else {
        // At ecliptic pole: choose ecliptic X as the north direction
        let x = DVec3::X;
        (x - x.dot(up) * up).normalize()
    };
    // north × east = up  (right-handed local frame: X=north, Y=east, Z=up)
    let east = up.cross(north);
    DMat3::from_cols(north, east, up)
}

#[cfg(test)]
mod tests {
    use super::*;
    const OBLIQUITY: f64 = 23.439_291_1_f64 * std::f64::consts::PI / 180.0;
    const TOL: f64 = 1e-12;

    fn approx_eq(a: DVec3, b: DVec3) -> bool {
        (a - b).length() < TOL
    }

    #[test]
    fn ecliptic_equatorial_roundtrip_x_axis() {
        let v = DVec3::new(1.0, 0.0, 0.0);
        let eq = ecliptic_to_equatorial(v, OBLIQUITY);
        let back = equatorial_to_ecliptic(eq, OBLIQUITY);
        assert!(approx_eq(back, v));
    }

    #[test]
    fn ecliptic_equatorial_roundtrip_random() {
        let v = DVec3::new(0.5, 0.3, 0.8).normalize();
        let back = equatorial_to_ecliptic(ecliptic_to_equatorial(v, OBLIQUITY), OBLIQUITY);
        assert!(approx_eq(back, v));
    }

    #[test]
    fn orbital_in_ecliptic_plane_stays_in_plane() {
        // Zero inclination: orbital plane = ecliptic; ascending node irrelevant.
        let pos = DVec3::new(1.0, 0.0, 0.0);
        let out = orbital_to_ecliptic(pos, 0.0, 0.0);
        assert!((out.z).abs() < TOL);
    }

    #[test]
    fn orbital_ascending_node_direction() {
        // θ=0 (ascending node) with Ω=45°: should point at 45° in ecliptic plane.
        let omega = std::f64::consts::FRAC_PI_4;
        let pos = DVec3::new(1.0, 0.0, 0.0);
        let out = orbital_to_ecliptic(pos, omega, 0.1);
        assert!((out.x - omega.cos()).abs() < TOL);
        assert!((out.y - omega.sin()).abs() < TOL);
    }

    #[test]
    fn orbital_inclined_90deg_from_node_has_z_component() {
        // 90° past ascending node with non-zero inclination: position has Z > 0.
        let incl = 0.1;
        let pos = DVec3::new(0.0, 1.0, 0.0); // θ = 90°
        let out = orbital_to_ecliptic(pos, 0.0, incl);
        assert!(out.z > 0.0);
    }

    #[test]
    fn orbital_to_ecliptic_kepler_with_zero_arg_periapsis_matches_original() {
        // With arg_periapsis = 0, the Kepler transform should equal the original.
        let omega = std::f64::consts::FRAC_PI_4;
        let incl = 0.2;
        let pos = DVec3::new(0.7, 0.3, 0.0).normalize();
        let orig = orbital_to_ecliptic(pos, omega, incl);
        let kepler = orbital_to_ecliptic_kepler(pos, omega, incl, 0.0);
        assert!(
            approx_eq(orig, kepler),
            "orig={orig:?} kepler={kepler:?}"
        );
    }
}
