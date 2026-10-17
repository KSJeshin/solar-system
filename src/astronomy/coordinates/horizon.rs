use bevy::math::{DQuat, DVec3};

/// Compute the observer's local horizon frame (zenith, north, east) in the ecliptic J2000.0
/// frame.
///
/// `lat_deg`: geographic latitude in degrees (−90 south … +90 north).
/// `lon_deg`: geographic longitude in degrees (0 … 360 east).
/// `earth_orientation`: orientation quaternion that transforms body-fixed vectors to ecliptic.
///
/// Body-fixed convention (from spec):
///   +Z = geographic north pole
///   observer body-fixed direction = (cos lat · cos lon, cos lat · sin lon, sin lat)
///
/// Returns `(zenith, north, east)` — all unit vectors in ecliptic J2000.0 space.
///
/// * `zenith` — outward from Earth's centre through the observer.
/// * `north`  — geographic north projected onto the tangent plane, normalised.
/// * `east`   — `north × zenith` (right-hand convention; points east).
///
/// Pole singularity: when the observer is at a geographic pole, the tangent-plane
/// "north" direction is degenerate.  In that case we fall back to the body-fixed
/// prime-meridian X direction projected onto the tangent plane.
pub fn observer_local_frame(
    lat_deg: f64,
    lon_deg: f64,
    earth_orientation: DQuat,
) -> (DVec3, DVec3, DVec3) {
    let lat = lat_deg.to_radians();
    let lon = lon_deg.to_radians();

    // Body-fixed direction toward the observer
    let body_dir = DVec3::new(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin());

    // Zenith: rotate body-fixed direction to ecliptic frame
    let zenith = earth_orientation * body_dir;

    // Geographic north pole in ecliptic frame
    let north_pole_ecl = earth_orientation * DVec3::Z;

    // Project north-pole onto tangent plane (remove component along zenith)
    let north_candidate = north_pole_ecl - north_pole_ecl.dot(zenith) * zenith;
    let north = if north_candidate.length_squared() > 1e-20 {
        north_candidate.normalize()
    } else {
        // Observer is at a geographic pole: use prime-meridian direction as fallback
        let prime_meridian = earth_orientation * DVec3::X;
        let pm_proj = prime_meridian - prime_meridian.dot(zenith) * zenith;
        if pm_proj.length_squared() > 1e-20 {
            pm_proj.normalize()
        } else {
            // Degenerate: pick any perpendicular direction
            let aux = if zenith.dot(DVec3::X).abs() < 0.9 { DVec3::X } else { DVec3::Y };
            (aux - aux.dot(zenith) * zenith).normalize()
        }
    };

    // East = north × zenith (right-hand: positive east)
    let east = north.cross(zenith).normalize();

    (zenith, north, east)
}

/// Compute altitude and azimuth of a target direction as seen from the observer.
///
/// `target_dir`: unit vector pointing from the observer toward the target (ecliptic frame).
/// `zenith`, `north`, `east`: observer local frame from `observer_local_frame`.
///
/// Returns `(altitude_deg, azimuth_deg)`:
/// * altitude: −90 … +90 degrees above the horizon.
/// * azimuth: 0° = North, 90° = East, 180° = South, 270° = West (clockwise).
pub fn altitude_azimuth(
    target_dir: DVec3,
    zenith: DVec3,
    north: DVec3,
    east: DVec3,
) -> (f64, f64) {
    let dir = if target_dir.length_squared() > 0.0 {
        target_dir.normalize()
    } else {
        return (0.0, 0.0);
    };

    let alt_sin = dir.dot(zenith).clamp(-1.0, 1.0);
    let altitude_deg = alt_sin.asin().to_degrees();

    // If directly overhead (or underfoot) azimuth is undefined — return 0
    let horiz_sq = 1.0 - alt_sin * alt_sin;
    if horiz_sq < 1e-10 {
        return (altitude_deg, 0.0);
    }

    let north_comp = dir.dot(north);
    let east_comp = dir.dot(east);

    // atan2(east, north) gives angle from north measured toward east (clockwise when
    // viewed from above), wrapped to [0, 360).
    let azimuth_deg = east_comp.atan2(north_comp).to_degrees().rem_euclid(360.0);

    (altitude_deg, azimuth_deg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::DQuat;

    const TOL_DEG: f64 = 1e-8;

    // Identity orientation: body-fixed == ecliptic frame.
    fn identity_orientation() -> DQuat {
        DQuat::IDENTITY
    }

    /// At lat=0, lon=0, Sun directly overhead (+X ecliptic direction = zenith direction):
    /// altitude should be ≈ 90°.
    #[test]
    fn equator_observer_sun_at_noon_alt_90() {
        let orient = identity_orientation();
        let (zenith, north, east) = observer_local_frame(0.0, 0.0, orient);
        // With identity orientation, zenith at (0,0) = body-fixed (1, 0, 0)
        // Sun "directly overhead" means sun_dir == zenith
        let (alt, _az) = altitude_azimuth(zenith, zenith, north, east);
        assert!(
            (alt - 90.0).abs() < TOL_DEG,
            "expected altitude ≈ 90°, got {alt}"
        );
    }

    /// At lat=0, lon=0, Sun 90° to the side (along north direction):
    /// altitude should be ≈ 0°.
    #[test]
    fn equator_observer_sun_on_horizon() {
        let orient = identity_orientation();
        let (zenith, north, east) = observer_local_frame(0.0, 0.0, orient);
        // Sun in the direction of north → on the horizon
        let (alt, _az) = altitude_azimuth(north, zenith, north, east);
        assert!(
            alt.abs() < TOL_DEG,
            "expected altitude ≈ 0°, got {alt}"
        );
    }

    /// At lat=90 (north pole), zenith should point toward Earth's geographic north pole.
    /// With identity orientation, Earth's north pole = body-fixed +Z = ecliptic +Z.
    #[test]
    fn north_pole_observer_zenith_is_north_pole() {
        let orient = identity_orientation();
        let (zenith, _north, _east) = observer_local_frame(90.0, 0.0, orient);
        // body-fixed (sin 90, 0, cos 90) ... wait — body-fixed = (cos90*cos0, cos90*sin0, sin90) = (0,0,1) = Z
        let expected = DVec3::Z;
        assert!(
            (zenith - expected).length() < TOL_DEG,
            "zenith at north pole should be DVec3::Z, got {zenith:?}"
        );
    }

    /// Target in the north direction → azimuth = 0°.
    #[test]
    fn azimuth_north_is_zero() {
        let orient = identity_orientation();
        let (zenith, north, east) = observer_local_frame(45.0, 0.0, orient);
        // Target directly to the north (on the horizon)
        let (_alt, az) = altitude_azimuth(north, zenith, north, east);
        assert!(
            az.abs() < TOL_DEG || (az - 360.0).abs() < TOL_DEG,
            "azimuth toward north should be 0° (or 360°), got {az}"
        );
    }

    /// Target in the east direction → azimuth = 90°.
    #[test]
    fn azimuth_east_is_90() {
        let orient = identity_orientation();
        let (zenith, north, east) = observer_local_frame(45.0, 0.0, orient);
        // Target directly to the east (on the horizon)
        let (_alt, az) = altitude_azimuth(east, zenith, north, east);
        assert!(
            (az - 90.0).abs() < TOL_DEG,
            "azimuth toward east should be 90°, got {az}"
        );
    }
}
