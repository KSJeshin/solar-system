use bevy::math::{DQuat, DVec3};
use solar_system::astronomy::coordinates::{altitude_azimuth, observer_local_frame};

const TOL: f64 = 1e-7;

// ── Cardinal azimuth tests ────────────────────────────────────────────────────

#[test]
fn azimuth_south_is_180() {
    let (zenith, north, east) = observer_local_frame(45.0, 0.0, DQuat::IDENTITY);
    let south = -north;
    let (_alt, az) = altitude_azimuth(south, zenith, north, east);
    assert!((az - 180.0).abs() < TOL, "south azimuth should be 180°, got {az}");
}

#[test]
fn azimuth_west_is_270() {
    let (zenith, north, east) = observer_local_frame(45.0, 0.0, DQuat::IDENTITY);
    let west = -east;
    let (_alt, az) = altitude_azimuth(west, zenith, north, east);
    assert!((az - 270.0).abs() < TOL, "west azimuth should be 270°, got {az}");
}

// ── Altitude sign tests ───────────────────────────────────────────────────────

#[test]
fn body_below_horizon_negative_altitude() {
    let (zenith, north, east) = observer_local_frame(0.0, 0.0, DQuat::IDENTITY);
    let nadir = -zenith;
    let (alt, _az) = altitude_azimuth(nadir, zenith, north, east);
    assert!(
        (alt + 90.0).abs() < TOL,
        "nadir should give altitude -90°, got {alt}"
    );
}

#[test]
fn body_on_ne_horizon_altitude_zero() {
    let (zenith, north, east) = observer_local_frame(30.0, 45.0, DQuat::IDENTITY);
    let ne = (north + east).normalize();
    let (alt, az) = altitude_azimuth(ne, zenith, north, east);
    assert!(alt.abs() < TOL, "NE horizon altitude should be 0°, got {alt}");
    assert!((az - 45.0).abs() < TOL, "NE azimuth should be 45°, got {az}");
}

// ── Frame orthogonality ───────────────────────────────────────────────────────

#[test]
fn observer_frame_vectors_are_orthonormal() {
    for (lat, lon) in [(0.0, 0.0), (45.0, 90.0), (-60.0, 270.0), (89.9, 0.0)] {
        let (zen, nor, eas) = observer_local_frame(lat, lon, DQuat::IDENTITY);
        assert!((zen.length() - 1.0).abs() < TOL, "zenith not unit at ({lat},{lon})");
        assert!((nor.length() - 1.0).abs() < TOL, "north not unit at ({lat},{lon})");
        assert!((eas.length() - 1.0).abs() < TOL, "east not unit at ({lat},{lon})");
        assert!(zen.dot(nor).abs() < TOL, "zenith⊥north failed at ({lat},{lon})");
        assert!(zen.dot(eas).abs() < TOL, "zenith⊥east failed at ({lat},{lon})");
        assert!(nor.dot(eas).abs() < TOL, "north⊥east failed at ({lat},{lon})");
    }
}

// ── North pole singularity ────────────────────────────────────────────────────

#[test]
fn north_pole_frame_is_valid() {
    let (zen, nor, eas) = observer_local_frame(90.0, 0.0, DQuat::IDENTITY);
    // At north pole, zenith = DVec3::Z
    assert!((zen - DVec3::Z).length() < TOL, "north pole zenith should be +Z");
    // north and east must be perpendicular to zenith and to each other
    assert!(zen.dot(nor).abs() < TOL, "north pole: zenith⊥north failed");
    assert!(zen.dot(eas).abs() < TOL, "north pole: zenith⊥east failed");
    assert!((nor.length() - 1.0).abs() < TOL, "north pole: north not unit");
}

// ── Rotated orientation ───────────────────────────────────────────────────────

#[test]
fn rotated_orientation_zenith_transforms_correctly() {
    // Rotate Earth 90° around body-fixed Z (spins to new orientation)
    let orient = DQuat::from_rotation_z(std::f64::consts::FRAC_PI_2);
    let (zen, nor, eas) = observer_local_frame(0.0, 0.0, orient);
    // Body-fixed (1,0,0) rotated 90° around Z → (0,1,0)
    let expected_zenith = DVec3::Y;
    assert!(
        (zen - expected_zenith).length() < TOL,
        "zenith after 90° Z-rotation should be +Y, got {zen:?}"
    );
    // Frame must remain orthonormal
    assert!(zen.dot(nor).abs() < TOL);
    assert!(zen.dot(eas).abs() < TOL);
}

// ── Round-trip: az/alt → direction → az/alt ──────────────────────────────────

#[test]
fn alt_az_roundtrip() {
    let (zenith, north, east) = observer_local_frame(51.5, -0.1, DQuat::IDENTITY);
    for (target_alt, target_az) in [(30.0_f64, 45.0_f64), (60.0, 200.0), (10.0, 315.0)] {
        let pitch = target_alt.to_radians();
        let yaw = target_az.to_radians();
        let dir = north * pitch.cos() * yaw.cos()
            + east * pitch.cos() * yaw.sin()
            + zenith * pitch.sin();
        let (alt, az) = altitude_azimuth(dir, zenith, north, east);
        assert!(
            (alt - target_alt).abs() < 1e-6,
            "round-trip altitude: expected {target_alt}, got {alt}"
        );
        assert!(
            (az - target_az).abs() < 1e-6,
            "round-trip azimuth: expected {target_az}, got {az}"
        );
    }
}
