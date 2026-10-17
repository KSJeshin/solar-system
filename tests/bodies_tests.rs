use solar_system::bodies::BodyRegistry;
use std::path::Path;

fn data_dir() -> &'static Path {
    Path::new("data/bodies")
}

#[test]
fn loads_all_three_bodies() {
    let reg = BodyRegistry::load_default_bodies(data_dir()).unwrap();
    assert!(reg.get("sun").is_some());
    assert!(reg.get("earth").is_some());
    assert!(reg.get("moon").is_some());
}

#[test]
fn earth_parent_is_sun() {
    let reg = BodyRegistry::load_default_bodies(data_dir()).unwrap();
    let earth = reg.get("earth").unwrap();
    assert_eq!(earth.body.parent.as_deref(), Some("sun"));
}

#[test]
fn moon_parent_is_earth() {
    let reg = BodyRegistry::load_default_bodies(data_dir()).unwrap();
    let moon = reg.get("moon").unwrap();
    assert_eq!(moon.body.parent.as_deref(), Some("earth"));
}

#[test]
fn sun_has_no_parent() {
    let reg = BodyRegistry::load_default_bodies(data_dir()).unwrap();
    let sun = reg.get("sun").unwrap();
    assert!(sun.body.parent.is_none());
}

#[test]
fn physical_values_are_positive() {
    let reg = BodyRegistry::load_default_bodies(data_dir()).unwrap();
    for name in ["sun", "earth", "moon"] {
        let body = reg.get(name).unwrap();
        assert!(body.physical.mean_radius.value > 0.0, "{name} radius not positive");
        assert!(body.physical.mass.value > 0.0, "{name} mass not positive");
    }
}

#[test]
fn earth_orbital_period_reasonable() {
    let reg = BodyRegistry::load_default_bodies(data_dir()).unwrap();
    let earth = reg.get("earth").unwrap();
    let period_days = earth.orbital.as_ref().unwrap().period_sidereal_s.value / 86_400.0;
    // Should be close to 365.25636 days
    assert!((period_days - 365.25636).abs() < 0.01, "period = {period_days} days");
}

#[test]
fn moon_sidereal_period_matches_rotation_period() {
    let reg = BodyRegistry::load_default_bodies(data_dir()).unwrap();
    let moon = reg.get("moon").unwrap();
    let orb = moon.orbital.as_ref().unwrap().period_sidereal_s.value;
    let rot = moon.rotational.period_sidereal_s.value;
    let tol = orb * 1e-6;
    assert!((orb - rot).abs() < tol, "orbital={orb} rot={rot}");
}

#[test]
fn rejects_moon_loaded_before_earth() {
    let mut reg = BodyRegistry::new();
    // Load Sun first, then try Moon (Earth not loaded yet — should fail).
    reg.load_body(Path::new("data/bodies/sun.toml")).unwrap();
    let result = reg.load_body(Path::new("data/bodies/moon.toml"));
    assert!(result.is_err(), "expected error loading moon before earth");
}
