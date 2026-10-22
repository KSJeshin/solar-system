use bevy::math::DVec3;
use crate::astronomy::time::constants::{
    EARTH_EQUATORIAL_RADIUS_M, EARTH_RADIUS_M, MOON_RADIUS_M, SUN_RADIUS_M,
};

// ── Types ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EclipseKind {
    None,
    /// Moon is in Earth's penumbra only (visible darkening).
    LunarPenumbral,
    /// Moon partially enters Earth's umbra.
    LunarPartial,
    /// Moon fully inside Earth's umbra.
    LunarTotal,
    /// Moon's penumbra reaches Earth but umbra/antumbra does not (partial solar at all locations).
    SolarPartial,
    /// Moon's umbra reaches Earth's surface (total solar at the central line).
    SolarTotal,
    /// Moon is beyond umbra tip — antumbra reaches Earth (annular solar eclipse).
    SolarAnnular,
}

impl EclipseKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::None            => "None",
            Self::LunarPenumbral  => "Lunar Penumbral",
            Self::LunarPartial    => "Lunar Partial",
            Self::LunarTotal      => "Lunar Total",
            Self::SolarPartial    => "Solar Partial",
            Self::SolarTotal      => "Solar Total",
            Self::SolarAnnular    => "Solar Annular",
        }
    }

    pub fn is_solar(self) -> bool {
        matches!(self, Self::SolarPartial | Self::SolarTotal | Self::SolarAnnular)
    }

    pub fn is_lunar(self) -> bool {
        matches!(self, Self::LunarPenumbral | Self::LunarPartial | Self::LunarTotal)
    }
}

/// Shadow cone geometry for a spherical body in sunlight.
#[derive(Debug, Clone, Copy)]
pub struct ShadowCone {
    /// Tip of the umbra cone in ecliptic frame (m). Behind the caster, away from Sun.
    pub umbra_tip:       DVec3,
    /// Umbra half-angle (radians). Small: narrowing toward tip.
    pub umbra_half_angle: f64,
    /// Penumbra half-angle (radians). Large: widening away from caster.
    pub penumbra_half_angle: f64,
    /// Direction of the shadow axis (unit vector, from caster away from Sun).
    pub axis: DVec3,
    /// Distance from caster center to umbra tip (m).
    pub umbra_tip_dist: f64,
}

/// Complete eclipse state for the current simulation time.
#[derive(Debug, Clone)]
pub struct EclipseData {
    pub kind: EclipseKind,
    /// Angular separation between Moon and Sun as seen from Earth (radians).
    pub sun_moon_sep_rad: f64,
    /// Angular radius of Sun as seen from Earth (radians).
    pub sun_ang_radius_rad: f64,
    /// Angular radius of Moon as seen from Earth (radians).
    pub moon_ang_radius_rad: f64,
    /// Eclipse magnitude: fraction of Sun's diameter covered (solar) or
    /// fraction of Moon's diameter inside Earth's umbra (lunar). 0..=1+.
    pub magnitude: f64,
    /// Perpendicular distance from Moon centre to the Sun-Earth axis,
    /// in units of Earth's equatorial radius. Matches the NASA catalog
    /// convention: 0 = perfect alignment, >1 = outside Earth's disc.
    pub gamma: f64,
    /// Moon's shadow cone (for solar eclipse visualisation).
    pub moon_shadow: ShadowCone,
    /// Earth's shadow cone (for lunar eclipse visualisation).
    pub earth_shadow: ShadowCone,
}

impl Default for EclipseData {
    fn default() -> Self {
        let dummy_cone = ShadowCone {
            umbra_tip: DVec3::ZERO,
            umbra_half_angle: 0.0,
            penumbra_half_angle: 0.0,
            axis: DVec3::X,
            umbra_tip_dist: 0.0,
        };
        Self {
            kind: EclipseKind::None,
            sun_moon_sep_rad: 0.0,
            sun_ang_radius_rad: 0.0,
            moon_ang_radius_rad: 0.0,
            magnitude: 0.0,
            gamma: 0.0,
            moon_shadow: dummy_cone,
            earth_shadow: dummy_cone,
        }
    }
}

// ── Core computation ──────────────────────────────────────────────────────────

/// Build the shadow cone cast by `caster` (radius `r_caster`) in light from `sun_pos`
/// (radius `r_sun`). Origin is at `caster_pos`.
pub fn shadow_cone(
    sun_pos:     DVec3,
    caster_pos:  DVec3,
    r_sun:       f64,
    r_caster:    f64,
) -> ShadowCone {
    let to_sun = sun_pos - caster_pos;
    let d_sun  = to_sun.length();
    let axis   = -(to_sun / d_sun); // points away from Sun

    // Umbra tip distance from caster center
    let umbra_tip_dist = r_caster * d_sun / (r_sun - r_caster);
    let umbra_tip = caster_pos + axis * umbra_tip_dist;

    let umbra_half_angle    = ((r_sun - r_caster) / d_sun).asin();
    let penumbra_half_angle = ((r_sun + r_caster) / d_sun).asin();

    ShadowCone { umbra_tip, umbra_half_angle, penumbra_half_angle, axis, umbra_tip_dist }
}


/// Compute the full eclipse state from body positions (ecliptic frame, SI metres).
pub fn compute_eclipse(
    sun_pos:   DVec3,
    earth_pos: DVec3,
    moon_pos:  DVec3,
) -> EclipseData {
    let moon_shadow  = shadow_cone(sun_pos, moon_pos,  SUN_RADIUS_M,   MOON_RADIUS_M);
    let earth_shadow = shadow_cone(sun_pos, earth_pos, SUN_RADIUS_M,   EARTH_RADIUS_M);

    // Angular sizes from Earth (geocentric)
    let earth_to_sun  = sun_pos  - earth_pos;
    let earth_to_moon = moon_pos - earth_pos;
    let d_sun  = earth_to_sun.length();
    let d_moon = earth_to_moon.length();

    let sun_ang  = (SUN_RADIUS_M  / d_sun).asin();
    let moon_ang = (MOON_RADIUS_M / d_moon).asin();
    let sep = earth_to_sun.normalize().dot(earth_to_moon.normalize()).clamp(-1.0, 1.0).acos();

    // ── Solar eclipse: fundamental-plane (Besselian) classifier ──────────────
    // Correct criterion: Moon's penumbral cone must intersect Earth's disc.
    // Uses the shadow axis (Sun→Moon direction) rather than the geocentric separation,
    // so that the Moon's ~0.95° horizontal parallax is properly accounted for.
    let moon_between = earth_to_moon.dot(earth_to_sun) > 0.0 && d_moon < d_sun;

    let (solar_kind, solar_gamma) = if moon_between {
        // Shadow axis direction: from Sun through Moon (and beyond toward Earth).
        let a_hat = (moon_pos - sun_pos).normalize();
        // Earth relative to Moon, resolved along the shadow axis.
        let r_me = earth_pos - moon_pos;
        let z    = r_me.dot(a_hat);               // distance along axis from Moon to Earth's plane
        let rho  = (r_me - a_hat * z).length();   // perpendicular offset of Earth center from axis
        let gam  = rho / EARTH_EQUATORIAL_RADIUS_M;

        let d_sun_moon = (moon_pos - sun_pos).length();
        // Penumbra half-angle (outer tangent): grows away from caster.
        let alpha_p = ((SUN_RADIUS_M + MOON_RADIUS_M) / d_sun_moon).asin();
        // Umbra half-angle (inner tangent): narrows to tip.
        let alpha_u = ((SUN_RADIUS_M - MOON_RADIUS_M) / d_sun_moon).asin();

        // Penumbral and umbral radii at the fundamental plane (in Earth equatorial radii).
        let l1 = (z * alpha_p.tan() + MOON_RADIUS_M / alpha_p.cos()) / EARTH_EQUATORIAL_RADIUS_M;
        // l2 < 0 means umbra tip is beyond the plane → total shadow (no antumbra).
        // l2 > 0 means umbra tip falls short → antumbra continues past the plane → annular.
        let l2 = (z * alpha_u.tan() - MOON_RADIUS_M / alpha_u.cos()) / EARTH_EQUATORIAL_RADIUS_M;

        let kind = if gam > 1.0 + l1 {
            // Penumbra misses Earth entirely.
            EclipseKind::None
        } else if gam > 1.0 + l2.abs() {
            // Penumbra reaches Earth but umbra/antumbra does not.
            EclipseKind::SolarPartial
        } else if l2 < 0.0 {
            // Umbra extends past the fundamental plane: total eclipse on the central line.
            EclipseKind::SolarTotal
        } else {
            // Antumbra reaches Earth: annular eclipse on the central line.
            EclipseKind::SolarAnnular
        };
        (kind, gam)
    } else {
        (EclipseKind::None, 0.0)
    };

    // ── Lunar eclipse: angular Danjon classifier ──────────────────────────────
    // Uses limb-contact criterion (sigma < rho_u/p + s_M) with 1.01 atmospheric factor.
    // This correctly detects partial onset when Moon's limb first touches the umbra.
    let moon_far_side = earth_to_moon.dot(earth_to_sun) < 0.0;

    let (lunar_kind, lunar_mu, lunar_mp) = if moon_far_side && solar_kind == EclipseKind::None {
        // Parallaxes and semi-diameters (angular, geocentric).
        let pi_m = (EARTH_EQUATORIAL_RADIUS_M / d_moon).asin(); // lunar horizontal parallax
        let pi_s = (EARTH_EQUATORIAL_RADIUS_M / d_sun).asin();  // solar parallax
        let s_s  = (SUN_RADIUS_M  / d_sun).asin();              // solar semi-diameter
        let s_m  = (MOON_RADIUS_M / d_moon).asin();             // lunar semi-diameter

        // Danjon (×1.01) atmospheric enlargement of Earth's shadow.
        let rho_u = 1.01 * pi_m + pi_s - s_s; // umbral radius (angular)
        let rho_p = 1.01 * pi_m + pi_s + s_s; // penumbral radius (angular)

        // sigma: angular distance of Moon's centre from the antisolar point.
        let antisolar = -(earth_to_sun / d_sun);
        let sigma = antisolar.dot(earth_to_moon / d_moon).clamp(-1.0, 1.0).acos();

        // Magnitudes per Meeus ch.54 convention (limb-contact based).
        let mu = (rho_u + s_m - sigma) / (2.0 * s_m); // umbral magnitude
        let mp = (rho_p + s_m - sigma) / (2.0 * s_m); // penumbral magnitude

        let kind = if mp <= 0.0 {
            EclipseKind::None
        } else if mu <= 0.0 {
            EclipseKind::LunarPenumbral
        } else if mu < 1.0 {
            EclipseKind::LunarPartial
        } else {
            EclipseKind::LunarTotal
        };
        (kind, mu, mp)
    } else {
        (EclipseKind::None, 0.0, 0.0)
    };

    let kind = if solar_kind != EclipseKind::None { solar_kind } else { lunar_kind };

    // Gamma: use shadow-axis (Besselian) value for solar; geocentric projection for lunar.
    let gamma = if solar_kind != EclipseKind::None {
        solar_gamma
    } else {
        let sun_dir = earth_to_sun / d_sun;
        let moon_perp = earth_to_moon - sun_dir * earth_to_moon.dot(sun_dir);
        moon_perp.length() / EARTH_EQUATORIAL_RADIUS_M
    };

    let magnitude = match kind {
        EclipseKind::SolarTotal | EclipseKind::SolarAnnular => 1.0,
        EclipseKind::SolarPartial => {
            let overlap = sun_ang + moon_ang - sep;
            (overlap / (2.0 * sun_ang)).clamp(0.0, 1.0)
        }
        EclipseKind::LunarTotal    => lunar_mu.clamp(1.0, 3.0),
        EclipseKind::LunarPartial  => lunar_mu.clamp(0.0, 1.0),
        EclipseKind::LunarPenumbral => lunar_mp.clamp(0.0, 1.0),
        EclipseKind::None => 0.0,
    };

    EclipseData {
        kind,
        sun_moon_sep_rad: sep,
        sun_ang_radius_rad: sun_ang,
        moon_ang_radius_rad: moon_ang,
        magnitude,
        gamma,
        moon_shadow,
        earth_shadow,
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astronomy::time::constants::{
        AU_M, EARTH_EQUATORIAL_RADIUS_M, EARTH_SEMI_MAJOR_AXIS_M, MOON_SEMI_MAJOR_AXIS_M,
    };

    fn default_positions() -> (DVec3, DVec3, DVec3) {
        let sun   = DVec3::ZERO;
        let earth = DVec3::new(AU_M, 0.0, 0.0);
        // Quarter-moon: Moon perpendicular to the Sun-Earth axis — no eclipse possible
        let moon  = earth + DVec3::new(0.0, MOON_SEMI_MAJOR_AXIS_M, 0.0);
        (sun, earth, moon)
    }

    #[test]
    fn no_eclipse_at_quarter_moon_position() {
        let (sun, earth, moon) = default_positions();
        let data = compute_eclipse(sun, earth, moon);
        assert_eq!(data.kind, EclipseKind::None,
            "Moon at 90 deg elongation (quarter moon) should give no eclipse, got {:?}", data.kind);
    }

    #[test]
    fn perfect_solar_alignment_is_total_or_annular() {
        // Moon exactly between Earth and Sun at mean distances
        let sun   = DVec3::ZERO;
        let earth = DVec3::new(EARTH_SEMI_MAJOR_AXIS_M, 0.0, 0.0);
        let moon  = earth - DVec3::new(MOON_SEMI_MAJOR_AXIS_M, 0.0, 0.0); // toward Sun
        let data  = compute_eclipse(sun, earth, moon);
        assert!(
            data.kind == EclipseKind::SolarTotal || data.kind == EclipseKind::SolarAnnular,
            "perfect alignment should give total or annular solar eclipse, got {:?}", data.kind
        );
    }

    #[test]
    fn perfect_lunar_alignment_is_total() {
        // Moon exactly behind Earth from Sun
        let sun   = DVec3::ZERO;
        let earth = DVec3::new(EARTH_SEMI_MAJOR_AXIS_M, 0.0, 0.0);
        let moon  = earth + DVec3::new(MOON_SEMI_MAJOR_AXIS_M, 0.0, 0.0); // away from Sun
        let data  = compute_eclipse(sun, earth, moon);
        assert_eq!(data.kind, EclipseKind::LunarTotal,
            "Moon directly behind Earth should give lunar total eclipse, got {:?}", data.kind);
    }

    #[test]
    fn solar_eclipse_magnitude_full_coverage() {
        let sun   = DVec3::ZERO;
        let earth = DVec3::new(EARTH_SEMI_MAJOR_AXIS_M, 0.0, 0.0);
        let moon  = earth - DVec3::new(MOON_SEMI_MAJOR_AXIS_M, 0.0, 0.0);
        let data  = compute_eclipse(sun, earth, moon);
        assert!(data.magnitude > 0.9,
            "perfect alignment magnitude should be ≥ 0.9, got {}", data.magnitude);
    }

    #[test]
    fn lunar_eclipse_magnitude_full_coverage() {
        let sun   = DVec3::ZERO;
        let earth = DVec3::new(EARTH_SEMI_MAJOR_AXIS_M, 0.0, 0.0);
        let moon  = earth + DVec3::new(MOON_SEMI_MAJOR_AXIS_M, 0.0, 0.0);
        let data  = compute_eclipse(sun, earth, moon);
        assert!(data.magnitude > 0.9,
            "perfect lunar alignment magnitude should be ≥ 0.9, got {}", data.magnitude);
    }

    #[test]
    fn near_miss_lateral_no_eclipse() {
        // Moon offset laterally by 10× Moon radii.
        // With the Besselian classifier the penumbra can reach Earth out to ~gamma=1.55,
        // equivalent to ~9× Moon radii of lateral offset. 10× is safely outside.
        let sun   = DVec3::ZERO;
        let earth = DVec3::new(EARTH_SEMI_MAJOR_AXIS_M, 0.0, 0.0);
        let lateral_offset = MOON_RADIUS_M * 10.0;
        let moon_new  = earth - DVec3::new(MOON_SEMI_MAJOR_AXIS_M, 0.0, lateral_offset);
        let moon_full = earth + DVec3::new(MOON_SEMI_MAJOR_AXIS_M, 0.0, lateral_offset);
        let d_new  = compute_eclipse(sun, earth, moon_new);
        let d_full = compute_eclipse(sun, earth, moon_full);
        assert_eq!(d_new.kind,  EclipseKind::None, "10x lateral new moon should not eclipse");
        assert_eq!(d_full.kind, EclipseKind::None, "10x lateral full moon should not eclipse");
    }

    #[test]
    fn solar_eclipse_at_perigee_is_total() {
        // Moon at perigee: umbra tip extends past Earth → Total
        let a = MOON_SEMI_MAJOR_AXIS_M;
        let e = 0.0549_f64;
        let perigee = a * (1.0 - e);
        let sun   = DVec3::ZERO;
        let earth = DVec3::new(EARTH_SEMI_MAJOR_AXIS_M, 0.0, 0.0);
        let moon  = earth - DVec3::new(perigee, 0.0, 0.0);
        let data  = compute_eclipse(sun, earth, moon);
        assert_eq!(data.kind, EclipseKind::SolarTotal,
            "Moon at perigee should give SolarTotal, got {:?}", data.kind);
    }

    #[test]
    fn solar_eclipse_at_apogee_is_annular() {
        // Moon at apogee: umbra tip falls short of Earth → Annular
        let a = MOON_SEMI_MAJOR_AXIS_M;
        let e = 0.0549_f64;
        let apogee = a * (1.0 + e);
        let sun   = DVec3::ZERO;
        let earth = DVec3::new(EARTH_SEMI_MAJOR_AXIS_M, 0.0, 0.0);
        let moon  = earth - DVec3::new(apogee, 0.0, 0.0);
        let data  = compute_eclipse(sun, earth, moon);
        assert_eq!(data.kind, EclipseKind::SolarAnnular,
            "Moon at apogee should give SolarAnnular, got {:?}", data.kind);
    }

    #[test]
    fn gamma_zero_at_perfect_solar_alignment() {
        let sun   = DVec3::ZERO;
        let earth = DVec3::new(EARTH_SEMI_MAJOR_AXIS_M, 0.0, 0.0);
        let moon  = earth - DVec3::new(MOON_SEMI_MAJOR_AXIS_M, 0.0, 0.0);
        let data  = compute_eclipse(sun, earth, moon);
        assert!(data.gamma < 1e-6,
            "perfect solar alignment should have gamma ≈ 0, got {}", data.gamma);
    }

    #[test]
    fn gamma_nonzero_at_quarter_moon() {
        let (sun, earth, moon) = default_positions();
        let data = compute_eclipse(sun, earth, moon);
        // Moon at 90° elongation: perpendicular distance from Sun-Earth axis ≈ Moon semi-major axis
        let expected_gamma = MOON_SEMI_MAJOR_AXIS_M / EARTH_EQUATORIAL_RADIUS_M;
        assert!((data.gamma - expected_gamma).abs() / expected_gamma < 0.01,
            "quarter-moon gamma should be ~{expected_gamma:.1}, got {}", data.gamma);
    }

    #[test]
    fn shadow_cone_umbra_tip_distance_is_positive() {
        let cone = shadow_cone(DVec3::ZERO, DVec3::new(AU_M, 0.0, 0.0), SUN_RADIUS_M, MOON_RADIUS_M);
        assert!(cone.umbra_tip_dist > 0.0, "umbra tip distance must be positive");
        assert!(cone.umbra_tip_dist < AU_M, "umbra tip must be closer than Earth-Sun distance");
    }

    #[test]
    fn umbra_half_angle_is_small() {
        let cone = shadow_cone(DVec3::ZERO, DVec3::new(AU_M, 0.0, 0.0), SUN_RADIUS_M, EARTH_RADIUS_M);
        assert!(cone.umbra_half_angle > 0.0 && cone.umbra_half_angle < 0.01,
            "Earth umbra half-angle should be tiny (~0.0043 rad), got {}", cone.umbra_half_angle);
    }

    #[test]
    fn angular_sizes_reasonable() {
        let (sun, earth, moon) = default_positions();
        let data = compute_eclipse(sun, earth, moon);
        // Sun angular radius from Earth: ~0.267° = 0.00466 rad
        assert!((data.sun_ang_radius_rad - 0.00466).abs() < 0.0002,
            "Sun angular radius should be ~0.00466 rad, got {}", data.sun_ang_radius_rad);
        // Moon angular radius from Earth at mean distance: ~0.259° = 0.00452 rad
        assert!((data.moon_ang_radius_rad - 0.00452).abs() < 0.0002,
            "Moon angular radius should be ~0.00452 rad, got {}", data.moon_ang_radius_rad);
    }
}
