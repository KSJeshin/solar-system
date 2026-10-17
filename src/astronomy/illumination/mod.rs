use std::f64::consts::TAU;

use bevy::math::DVec3;

/// Named phase of the Moon.
#[derive(Debug, Clone, PartialEq)]
pub enum MoonPhase {
    New,
    WaxingCrescent,
    FirstQuarter,
    WaxingGibbous,
    Full,
    WaningGibbous,
    LastQuarter,
    WaningCrescent,
}

impl MoonPhase {
    pub fn name(&self) -> &'static str {
        match self {
            Self::New            => "New Moon",
            Self::WaxingCrescent => "Waxing Crescent",
            Self::FirstQuarter   => "First Quarter",
            Self::WaxingGibbous  => "Waxing Gibbous",
            Self::Full           => "Full Moon",
            Self::WaningGibbous  => "Waning Gibbous",
            Self::LastQuarter    => "Last Quarter",
            Self::WaningCrescent => "Waning Crescent",
        }
    }
}

/// Illumination and phase state of the Moon.
#[derive(Debug, Clone)]
pub struct MoonPhaseData {
    /// Illuminated fraction of the lunar disc, 0.0 (New) – 1.0 (Full).
    pub illuminated_fraction: f64,
    /// Named phase.
    pub phase: MoonPhase,
    /// Geocentric ecliptic elongation of Moon from Sun, 0°–360°.
    /// 0° = New, 90° = First Quarter, 180° = Full, 270° = Last Quarter.
    pub elongation_deg: f64,
    /// Earth–Sun distance (metres).
    pub earth_sun_dist_m: f64,
    /// Earth–Moon distance (metres).
    pub earth_moon_dist_m: f64,
}

/// Compute Moon phase from ecliptic J2000.0 positions centred on the Sun (metres).
pub fn compute_moon_phase(sun_pos: DVec3, earth_pos: DVec3, moon_pos: DVec3) -> MoonPhaseData {
    let earth_to_sun  = sun_pos  - earth_pos;
    let earth_to_moon = moon_pos - earth_pos;

    let earth_sun_dist_m  = earth_to_sun.length();
    let earth_moon_dist_m = earth_to_moon.length();

    let sun_dir  = earth_to_sun.normalize();
    let moon_dir = earth_to_moon.normalize();

    // Unsigned angle between Sun and Moon as seen from Earth, [0, π].
    let cos_elong = sun_dir.dot(moon_dir).clamp(-1.0, 1.0);

    // Standard illuminated-fraction formula: 0 at New, 1 at Full.
    let illuminated_fraction = (1.0 - cos_elong) / 2.0;

    // Signed elongation via geocentric ecliptic longitudes projected onto xy plane.
    // This distinguishes waxing (0°–180°) from waning (180°–360°).
    let sun_lon  = earth_to_sun.y.atan2(earth_to_sun.x);
    let moon_lon = earth_to_moon.y.atan2(earth_to_moon.x);
    let elongation_deg = (moon_lon - sun_lon).rem_euclid(TAU).to_degrees();

    let phase = phase_from_elongation_deg(elongation_deg);

    MoonPhaseData {
        illuminated_fraction,
        phase,
        elongation_deg,
        earth_sun_dist_m,
        earth_moon_dist_m,
    }
}

fn phase_from_elongation_deg(deg: f64) -> MoonPhase {
    if deg < 11.0 || deg >= 350.0 {
        MoonPhase::New
    } else if deg < 81.0 {
        MoonPhase::WaxingCrescent
    } else if deg < 101.0 {
        MoonPhase::FirstQuarter
    } else if deg < 171.0 {
        MoonPhase::WaxingGibbous
    } else if deg < 191.0 {
        MoonPhase::Full
    } else if deg < 261.0 {
        MoonPhase::WaningGibbous
    } else if deg < 281.0 {
        MoonPhase::LastQuarter
    } else {
        MoonPhase::WaningCrescent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AU:    f64 = 1.495_978_707e11;
    const MOON_R: f64 = 384_400_000.0;

    /// Build test positions for a given geocentric elongation of the Moon from the Sun.
    /// Earth is at (AU, 0, 0); Sun at origin; Moon placed at the given elongation.
    fn positions(elongation_deg: f64) -> (DVec3, DVec3, DVec3) {
        let sun   = DVec3::ZERO;
        let earth = DVec3::new(AU, 0.0, 0.0);
        // Sun geocentric lon = 180°; Moon geocentric lon = 180° + elongation.
        let moon_lon = (180.0_f64 + elongation_deg).to_radians();
        let moon = earth + DVec3::new(moon_lon.cos() * MOON_R, moon_lon.sin() * MOON_R, 0.0);
        (sun, earth, moon)
    }

    #[test]
    fn new_moon_zero_illumination() {
        let (sun, earth, moon) = positions(0.0);
        let d = compute_moon_phase(sun, earth, moon);
        assert!(d.illuminated_fraction < 0.01, "fraction={}", d.illuminated_fraction);
        assert_eq!(d.phase, MoonPhase::New);
    }

    #[test]
    fn full_moon_full_illumination() {
        let (sun, earth, moon) = positions(180.0);
        let d = compute_moon_phase(sun, earth, moon);
        assert!(d.illuminated_fraction > 0.99, "fraction={}", d.illuminated_fraction);
        assert_eq!(d.phase, MoonPhase::Full);
    }

    #[test]
    fn first_quarter_half_illumination() {
        let (sun, earth, moon) = positions(90.0);
        let d = compute_moon_phase(sun, earth, moon);
        assert!((d.illuminated_fraction - 0.5).abs() < 0.01, "fraction={}", d.illuminated_fraction);
        assert_eq!(d.phase, MoonPhase::FirstQuarter);
    }

    #[test]
    fn last_quarter_half_illumination() {
        let (sun, earth, moon) = positions(270.0);
        let d = compute_moon_phase(sun, earth, moon);
        assert!((d.illuminated_fraction - 0.5).abs() < 0.01, "fraction={}", d.illuminated_fraction);
        assert_eq!(d.phase, MoonPhase::LastQuarter);
    }

    #[test]
    fn waxing_crescent() {
        let (sun, earth, moon) = positions(45.0);
        let d = compute_moon_phase(sun, earth, moon);
        assert_eq!(d.phase, MoonPhase::WaxingCrescent);
    }

    #[test]
    fn waxing_gibbous() {
        let (sun, earth, moon) = positions(135.0);
        let d = compute_moon_phase(sun, earth, moon);
        assert_eq!(d.phase, MoonPhase::WaxingGibbous);
    }

    #[test]
    fn waning_gibbous() {
        let (sun, earth, moon) = positions(225.0);
        let d = compute_moon_phase(sun, earth, moon);
        assert_eq!(d.phase, MoonPhase::WaningGibbous);
    }

    #[test]
    fn waning_crescent() {
        let (sun, earth, moon) = positions(315.0);
        let d = compute_moon_phase(sun, earth, moon);
        assert_eq!(d.phase, MoonPhase::WaningCrescent);
    }

    #[test]
    fn approaching_new_moon_at_355() {
        let (sun, earth, moon) = positions(355.0);
        let d = compute_moon_phase(sun, earth, moon);
        assert_eq!(d.phase, MoonPhase::New);
    }

    #[test]
    fn distances_are_positive() {
        let (sun, earth, moon) = positions(90.0);
        let d = compute_moon_phase(sun, earth, moon);
        assert!(d.earth_sun_dist_m > 0.0);
        assert!(d.earth_moon_dist_m > 0.0);
        assert!((d.earth_sun_dist_m - AU).abs() / AU < 0.001);
        assert!((d.earth_moon_dist_m - MOON_R).abs() / MOON_R < 0.001);
    }
}
