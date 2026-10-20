/// Seconds in one mean solar day.
pub const SECONDS_PER_DAY: f64 = 86_400.0;

/// Seconds in one Julian year (365.25 days).
pub const SECONDS_PER_JULIAN_YEAR: f64 = 365.25 * SECONDS_PER_DAY;

/// 1 Astronomical Unit in metres — IAU 2012 Resolution B2.
pub const AU_M: f64 = 1.495_978_707e11;

// ── Sun ──────────────────────────────────────────────────────────────────────

/// Sun mean photospheric radius (m) — IAU 2015 nominal solar values; Prša et al. 2016.
pub const SUN_RADIUS_M: f64 = 695_700_000.0;

/// Sun mass (kg) — IAU 2015 nominal solar mass parameter / G.
pub const SUN_MASS_KG: f64 = 1.989e30;

/// Sun axial obliquity to the ecliptic plane (radians) — IAU WGCCRE 2015 (7.25°).
pub const SUN_OBLIQUITY_RAD: f64 = 7.25 * std::f64::consts::PI / 180.0;

/// Sun sidereal rotation period (s) — Carrington rotation, equatorial (≈ 25.38 days).
pub const SUN_SIDEREAL_ROTATION_S: f64 = 25.38 * 86_400.0;

// ── Earth ─────────────────────────────────────────────────────────────────────

/// Earth volumetric mean radius (m) — NASA GSFC Earth Fact Sheet.
pub const EARTH_RADIUS_M: f64 = 6_371_000.0;

/// Earth mass (kg) — NASA GSFC Earth Fact Sheet.
pub const EARTH_MASS_KG: f64 = 5.9722e24;

/// Earth sidereal rotation period (s) — NASA GSFC (≈ 23 h 56 min 4.09 s).
pub const EARTH_SIDEREAL_DAY_S: f64 = 86_164.0905;

/// Earth sidereal orbital period (s) — NASA GSFC (365.25636 days).
pub const EARTH_SIDEREAL_YEAR_S: f64 = 365.256_36 * SECONDS_PER_DAY;

/// Earth mean semi-major axis (m) = 1 AU.
pub const EARTH_SEMI_MAJOR_AXIS_M: f64 = AU_M;

/// Earth axial obliquity at J2000.0 (radians) — IAU WGCCRE 2015 (23.4392911°).
pub const EARTH_OBLIQUITY_RAD: f64 = 23.439_291_1 * std::f64::consts::PI / 180.0;

/// Earth orbital eccentricity at J2000.0 — NASA GSFC.
pub const EARTH_ECCENTRICITY: f64 = 0.016_708_6;

/// Earth mean longitude at J2000.0 (radians) — Standish (1992) approximate elements.
pub const EARTH_MEAN_LONGITUDE_J2000_RAD: f64 = 100.464_571_66 * std::f64::consts::PI / 180.0;

// ── Moon ──────────────────────────────────────────────────────────────────────

/// Moon mean radius (m) — NASA GSFC Moon Fact Sheet.
pub const MOON_RADIUS_M: f64 = 1_737_400.0;

/// Moon mass (kg) — NASA GSFC Moon Fact Sheet.
pub const MOON_MASS_KG: f64 = 7.342e22;

/// Moon mean semi-major axis from Earth (m) — NASA GSFC.
pub const MOON_SEMI_MAJOR_AXIS_M: f64 = 384_400_000.0;

/// Moon sidereal orbital period (s) — NASA GSFC (27.321661 days).
pub const MOON_SIDEREAL_PERIOD_S: f64 = 27.321_661 * SECONDS_PER_DAY;

/// Moon orbital inclination to ecliptic plane (radians) — NASA GSFC (5.145°).
pub const MOON_INCLINATION_RAD: f64 = 5.145 * std::f64::consts::PI / 180.0;

/// Moon mean longitude at J2000.0 (radians) — approximate.
pub const MOON_MEAN_LONGITUDE_J2000_RAD: f64 = 218.316_5 * std::f64::consts::PI / 180.0;

/// Moon longitude of ascending node at J2000.0 (radians) — approximate.
pub const MOON_ASCENDING_NODE_J2000_RAD: f64 = 125.044_5 * std::f64::consts::PI / 180.0;

// ── Keplerian elements (Phase 5) ──────────────────────────────────────────────

/// Earth argument of periapsis at J2000.0 (radians) — longitude of perihelion (Ω≈0° for ecliptic frame).
pub const EARTH_ARG_PERIAPSIS_RAD: f64 = 102.9373 * std::f64::consts::PI / 180.0;

/// Earth mean anomaly at J2000.0 (radians) — M = L − ϖ = 100.4646° − 102.9373°.
pub const EARTH_MEAN_ANOMALY_J2000_RAD: f64 = 357.5272 * std::f64::consts::PI / 180.0;

/// Moon orbital eccentricity — NASA GSFC Moon Fact Sheet.
pub const MOON_ECCENTRICITY: f64 = 0.0549;

/// Moon argument of perigee at J2000.0 (radians) — Chapront approximate elements.
pub const MOON_ARG_PERIAPSIS_RAD: f64 = 318.0634 * std::f64::consts::PI / 180.0;

/// Moon mean anomaly at J2000.0 (radians) — M = L − Ω − ω = 218.3165° − 125.0445° − 318.0634°.
pub const MOON_MEAN_ANOMALY_J2000_RAD: f64 = 135.209 * std::f64::consts::PI / 180.0;

/// Moon ascending node regression rate (°/day). Negative = retrograde.
/// One full regression cycle ≈ 6 793.5 days (18.60 years).
/// Source: Chapront-Touzé & Chapront (1988), ELP 2000-82B.
pub const MOON_NODE_REGRESSION_RATE_DEG_PER_DAY: f64 = -0.052_953_877;

/// Moon argument-of-perigee precession rate (°/day). Positive = prograde.
/// One full apsidal cycle ≈ 3 231.5 days (8.85 years).
/// Source: Chapront-Touzé & Chapront (1988).
pub const MOON_PERIGEE_PRECESSION_RATE_DEG_PER_DAY: f64 = 0.111_404_016;

/// Earth equatorial radius (m) — WGS-84.
/// Used for eclipse gamma calculations (NASA convention: gamma in Earth equatorial radii).
pub const EARTH_EQUATORIAL_RADIUS_M: f64 = 6_378_137.0;

/// Compute ΔT = TT − UT (seconds) for a given decimal year, using the
/// IAU/USNO polynomial valid for 2000–2050.
/// Reference: Meeus, "Astronomical Algorithms" 2nd ed., chapter 10.
pub fn delta_t_seconds(decimal_year: f64) -> f64 {
    let u = decimal_year - 2000.0;
    62.92 + 0.32217 * u + 0.005_589 * u * u
}
