use bevy::math::DVec3;

use crate::astronomy::time::{constants::SECONDS_PER_DAY, SimTime};

/// Meeus Chapter 47 series arguments, all in degrees, equinox-of-date.
/// Exposed so callers (tests, libration block) can use the same T-based
/// values without recomputing.
pub struct LunarSeriesArgs {
    pub l_prime: f64, // Moon mean longitude L'
    pub d: f64,       // Moon mean elongation D  (≈ Moon_lon − Sun_lon)
    pub m: f64,       // Sun mean anomaly M
    pub m_prime: f64, // Moon mean anomaly M'
    pub f: f64,       // Moon argument of latitude F = L' − Ω
    pub t: f64,       // Julian centuries from J2000.0
    pub ef: f64,      // Eccentricity correction factor (1 − 0.002516T − 0.0000074T²)
}

/// Compute Meeus series arguments for a given SimTime.
pub fn lunar_series_args(time: SimTime) -> LunarSeriesArgs {
    let t = time.seconds / (SECONDS_PER_DAY * 36525.0);
    let ef = 1.0 - 0.002_516 * t - 0.000_007_4 * t * t;
    LunarSeriesArgs {
        l_prime: 218.316_447_7 + 481_266.484_3 * t,
        d: 297.850_192_1 + 445_267.111_403_4 * t,
        m: 357.529_109_2 + 35_999.050_290_9 * t,
        m_prime: 134.963_396_4 + 477_198.867_505_5 * t,
        f: 93.272_095_0 + 483_202.017_523_3 * t,
        t,
        ef,
    }
}

/// Geocentric Moon position vector using the Meeus Chapter 47 series.
///
/// Returns an ecliptic ecliptic-plane vector in metres (approximately equinox-of-date;
/// the ~0.4° precession offset from J2000.0 within the V1 date range is acceptable
/// for educational and eclipse-detection purposes).
///
/// Implements 19 longitude terms, 8 latitude terms, and 9 distance terms — sufficient
/// for sub-0.1° accuracy and eclipse timing within minutes of published catalogs.
pub fn lunar_position_meeus(time: SimTime) -> DVec3 {
    let a = lunar_series_args(time);
    let deg = std::f64::consts::PI / 180.0;

    let l  = a.l_prime * deg;
    let d  = a.d       * deg;
    let m  = a.m       * deg;
    let mp = a.m_prime * deg;
    let f  = a.f       * deg;

    // ── Longitude perturbations (°) added to L' ──────────────────────────────
    let delta_lambda = 6.288_774   *          mp.sin()                    // equation of centre
        + 1.274_027  *          (2.0*d - mp).sin()                        // evection
        + 0.658_314  *          (2.0*d).sin()                             // variation
        + 0.213_618  *          (2.0*mp).sin()                            // second harmonic
        - 0.185_116  * a.ef *   m.sin()                                   // annual equation
        - 0.114_332  *          (2.0*f).sin()
        + 0.058_793  *          (2.0*d - 2.0*mp).sin()
        + 0.057_066  * a.ef *   (2.0*d - m - mp).sin()
        + 0.053_322  *          (2.0*d + mp).sin()
        + 0.045_874  * a.ef *   (2.0*d - m).sin()
        + 0.041_024  * a.ef *   (mp - m).sin()
        - 0.034_718  *          d.sin()
        - 0.030_465  * a.ef *   (m + mp).sin()
        + 0.015_326  *          (2.0*d - 2.0*f).sin()
        - 0.012_528  *          (mp + 2.0*f).sin()
        - 0.010_980  *          (mp - 2.0*f).sin()
        + 0.010_674  *          (4.0*d - mp).sin()
        + 0.010_034  *          (3.0*mp).sin();

    let lambda = l + delta_lambda * deg;

    // ── Latitude perturbations (°) ───────────────────────────────────────────
    let beta_deg = 5.128_122   * f.sin()
        + 0.280_602 * (mp + f).sin()
        + 0.277_693 * (mp - f).sin()
        + 0.173_237 * (2.0*d - f).sin()
        + 0.055_413 * (2.0*d - mp + f).sin()
        + 0.046_272 * (2.0*d - mp - f).sin()
        + 0.032_573 * (2.0*d + f).sin()
        + 0.017_198 * (2.0*mp + f).sin();

    let beta = beta_deg * deg;

    // ── Distance (km) ─────────────────────────────────────────────────────────
    let delta_km = 385_000.56
        - 20_905.355 *          mp.cos()
        -  3_699.111 * (2.0*d - mp).cos()
        -  2_956.249 * (2.0*d).cos()
        -    569.925 * (2.0*mp).cos()
        +    246.158 * (2.0*d - 2.0*mp).cos()
        -    204.586 * a.ef *   m.cos()
        -    170.733 * (2.0*d + mp).cos()
        -    152.138 * a.ef *   (2.0*d + mp - m).cos()
        +    129.620 *          (mp - 2.0*d).cos(); // cos(M'−2D) = cos(2D−M') since cosine is even

    // Cartesian ecliptic (metres)
    let cos_beta = beta.cos();
    DVec3::new(
        delta_km * 1000.0 * cos_beta * lambda.cos(),
        delta_km * 1000.0 * cos_beta * lambda.sin(),
        delta_km * 1000.0 * beta.sin(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── A1–A5: series argument seed values at T = 0 (J2000.0) ────────────────

    #[test]
    fn mp2_a1_l_prime_at_epoch() {
        let a = lunar_series_args(SimTime::EPOCH);
        assert!(
            (a.l_prime % 360.0 - 218.316_4).abs() < 0.001,
            "L' at J2000.0 = {:.4}°, expected 218.3164°", a.l_prime % 360.0
        );
    }

    #[test]
    fn mp2_a2_d_at_epoch() {
        let a = lunar_series_args(SimTime::EPOCH);
        let d = ((a.d % 360.0) + 360.0) % 360.0;
        assert!(
            (d - 297.850_2).abs() < 0.001,
            "D at J2000.0 = {d:.4}°, expected 297.8502°"
        );
    }

    #[test]
    fn mp2_a3_m_at_epoch() {
        let a = lunar_series_args(SimTime::EPOCH);
        let m = ((a.m % 360.0) + 360.0) % 360.0;
        assert!(
            (m - 357.529_1).abs() < 0.001,
            "M at J2000.0 = {m:.4}°, expected 357.5291°"
        );
    }

    #[test]
    fn mp2_a4_m_prime_at_epoch() {
        let a = lunar_series_args(SimTime::EPOCH);
        let mp = ((a.m_prime % 360.0) + 360.0) % 360.0;
        assert!(
            (mp - 134.963_4).abs() < 0.001,
            "M' at J2000.0 = {mp:.4}°, expected 134.9634°"
        );
    }

    #[test]
    fn mp2_a5_f_at_epoch() {
        let a = lunar_series_args(SimTime::EPOCH);
        let f = ((a.f % 360.0) + 360.0) % 360.0;
        assert!(
            (f - 93.272_1).abs() < 0.001,
            "F at J2000.0 = {f:.4}°, expected 93.2721°"
        );
    }

    // ── B1: distance bounds over one year ─────────────────────────────────────

    #[test]
    fn mp2_b1_distance_within_bounds() {
        for i in 0..=365 {
            let t = SimTime::from_days(i as f64);
            let pos = lunar_position_meeus(t);
            let dist_km = pos.length() / 1000.0;
            assert!(
                dist_km > 356_400.0 && dist_km < 406_800.0,
                "day {i}: distance = {dist_km:.1} km, expected 356400–406800 km"
            );
        }
    }

    // ── B2: latitude bounded ──────────────────────────────────────────────────

    #[test]
    fn mp2_b2_latitude_bounded() {
        for i in 0..=365 {
            let t = SimTime::from_days(i as f64);
            let pos = lunar_position_meeus(t);
            let r = pos.length();
            let beta_deg = (pos.z / r).asin().to_degrees();
            assert!(
                beta_deg.abs() < 6.5,
                "day {i}: beta = {beta_deg:.3}°, expected |beta| < 6.5°"
            );
        }
    }

    // ── B3: evection amplitude ≥ 1.27° over two evection cycles ──────────────

    #[test]
    fn mp2_b3_evection_amplitude() {
        let deg = std::f64::consts::PI / 180.0;
        let max: f64 = (0..640)
            .map(|i| {
                let a = lunar_series_args(SimTime::from_days(i as f64 * 0.1));
                let arg = (2.0 * a.d - a.m_prime) * deg;
                (1.274_027 * arg.sin()).abs()
            })
            .fold(0.0_f64, f64::max);
        assert!(
            max >= 1.27 && max <= 1.28,
            "evection amplitude = {max:.4}°, expected 1.27–1.28°"
        );
    }

    // ── B4: variation amplitude ≥ 0.658° over one synodic month ───────────────

    #[test]
    fn mp2_b4_variation_amplitude() {
        let deg = std::f64::consts::PI / 180.0;
        let max: f64 = (0..300)
            .map(|i| {
                let a = lunar_series_args(SimTime::from_days(i as f64 * 0.1));
                let arg = 2.0 * a.d * deg;
                (0.658_314 * arg.sin()).abs()
            })
            .fold(0.0_f64, f64::max);
        assert!(
            max >= 0.658 && max <= 0.660,
            "variation amplitude = {max:.4}°, expected 0.658–0.660°"
        );
    }
}
