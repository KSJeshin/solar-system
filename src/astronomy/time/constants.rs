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
/// Used for the circular (Learning) model angular velocity and for circular-orbit period.
pub const MOON_SIDEREAL_PERIOD_S: f64 = 27.321_661 * SECONDS_PER_DAY;

/// Moon anomalistic orbital period (s) — NASA GSFC (27.554550 days, perigee to perigee).
/// Used for Keplerian mean-anomaly rate: M advances once per anomalistic month, not sidereal.
/// Relationship: 1/T_anom = 1/T_sid + omega_rate/360°.
pub const MOON_ANOMALISTIC_PERIOD_S: f64 = 27.554_550 * SECONDS_PER_DAY;

/// Moon orbital inclination to ecliptic plane (radians) — NASA GSFC (5.145°).
pub const MOON_INCLINATION_RAD: f64 = 5.145 * std::f64::consts::PI / 180.0;

/// Moon mean longitude at J2000.0 (radians) — Meeus Table 47.a.
pub const MOON_MEAN_LONGITUDE_J2000_RAD: f64 = 218.316_5 * std::f64::consts::PI / 180.0;

/// Moon longitude of ascending node at J2000.0 (radians) — Meeus Table 47.a.
pub const MOON_ASCENDING_NODE_J2000_RAD: f64 = 125.044_5 * std::f64::consts::PI / 180.0;

// ── Keplerian elements (Phase 5) ──────────────────────────────────────────────

/// Earth argument of periapsis at J2000.0 (radians) — longitude of perihelion (Ω≈0° for ecliptic frame).
pub const EARTH_ARG_PERIAPSIS_RAD: f64 = 102.9373 * std::f64::consts::PI / 180.0;

/// Earth mean anomaly at J2000.0 (radians) — M = L − ϖ = 100.4646° − 102.9373°.
pub const EARTH_MEAN_ANOMALY_J2000_RAD: f64 = 357.5272 * std::f64::consts::PI / 180.0;

/// Moon orbital eccentricity — NASA GSFC Moon Fact Sheet.
pub const MOON_ECCENTRICITY: f64 = 0.0549;

/// Moon argument of perigee at J2000.0 (radians) — Meeus Table 47.a.
/// omega0 = varpi0 - Omega0 = 83.3532° - 125.0445° = 318.3087° (mod 360°).
pub const MOON_ARG_PERIAPSIS_RAD: f64 = 318.308_698_6 * std::f64::consts::PI / 180.0;

/// Moon mean anomaly at J2000.0 (radians) — Meeus Table 47.a (M'0, taken directly).
pub const MOON_MEAN_ANOMALY_J2000_RAD: f64 = 134.963_396_4 * std::f64::consts::PI / 180.0;

/// Moon ascending node regression rate (°/day) in the fixed J2000.0 frame. Negative = retrograde.
/// Meeus equinox-of-date rate (−0.05295381) minus general precession (0.00003825) = −0.05299206.
/// One full regression cycle ≈ 18.61 years.
pub const MOON_NODE_REGRESSION_RATE_DEG_PER_DAY: f64 = -0.052_992_060;

/// Moon argument-of-perigee rate (°/day). Positive = prograde.
/// This is the rate of omega (argument of perigee), NOT varpi (longitude of perigee).
/// omega_rate = varpi_rate − Omega_rate = 0.11140408 − (−0.05295381) = 0.16435789 deg/day.
/// The J2000-frame correction cancels in this difference, so value is frame-independent.
/// One full apsidal cycle ≈ 2190.5 days (6.00 years).
pub const MOON_PERIGEE_PRECESSION_RATE_DEG_PER_DAY: f64 = 0.164_357_890;

/// Earth equatorial radius (m) — WGS-84.
/// Used for eclipse gamma calculations (NASA convention: gamma in Earth equatorial radii).
pub const EARTH_EQUATORIAL_RADIUS_M: f64 = 6_378_137.0;

/// Earth-Moon mass ratio: mu = Moon_mass / (Earth_mass + Moon_mass).
/// mu = 7.342e22 / (5.9722e24 + 7.342e22) = 0.0121506 — IAU WGCCRE 2015.
/// Used for the EMB split: r_Earth = r_EMB - mu*rho, r_Moon = r_EMB + (1-mu)*rho.
/// EMB offset from Earth's centre = mu * 384400 km ≈ 4671 km.
pub const EARTH_MOON_MASS_RATIO: f64 = 0.012_150_6;

/// TT − UTC in seconds for dates from 2017-01-01 onwards.
/// TT − TAI = 32.184 s (exact, IAU 1991 Resolution B1).
/// TAI − UTC = 37 s (since 2017-01-01; CGPM 2022 plans no new leap seconds before 2035).
/// For display of post-2017 dates: UTC = TT − 69.184 s.
/// Note: earlier dates have fewer leap seconds (e.g., 32 at J2000.0, giving TT−UTC = 64.184 s).
/// A full leap-second table is needed for exact pre-2017 UTC; the fixed value is used here.
pub const TT_MINUS_UTC_S: f64 = 69.184;

/// Compute ΔT = TT − UT1 (seconds) for a given decimal year.
/// ONLY for use before 1972 (pre-leap-second era) or for UT1 Earth rotation.
/// For UTC display of 1972-onwards dates, use TT_MINUS_UTC_S instead.
/// Reference: Espenak–Meeus 2006 polynomial for 2000–2050.
pub fn delta_t_seconds(decimal_year: f64) -> f64 {
    let u = decimal_year - 2000.0;
    62.92 + 0.32217 * u + 0.005_589 * u * u
}
