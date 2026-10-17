use std::f64::consts::{PI, TAU};

/// Wrap radians into [0, 2π).
pub fn wrap_tau(a: f64) -> f64 {
    a.rem_euclid(TAU)
}

/// Wrap radians into (-π, π].
pub fn wrap_pi(a: f64) -> f64 {
    let a = wrap_tau(a);
    if a > PI { a - TAU } else { a }
}

/// Degrees → radians.
#[inline]
pub fn to_rad(deg: f64) -> f64 {
    deg.to_radians()
}

/// Radians → degrees.
#[inline]
pub fn to_deg(rad: f64) -> f64 {
    rad.to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, PI, TAU};

    #[test]
    fn wrap_tau_keeps_zero() {
        assert_eq!(wrap_tau(0.0), 0.0);
    }

    #[test]
    fn wrap_tau_keeps_small_positive() {
        let a = 1.0;
        assert!((wrap_tau(a) - a).abs() < 1e-15);
    }

    #[test]
    fn wrap_tau_reduces_two_pi() {
        assert!(wrap_tau(TAU).abs() < 1e-15);
    }

    #[test]
    fn wrap_tau_reduces_negative() {
        let result = wrap_tau(-FRAC_PI_2);
        let expected = TAU - FRAC_PI_2;
        assert!((result - expected).abs() < 1e-15);
    }

    #[test]
    fn wrap_tau_large_positive() {
        let a = 5.0 * TAU + 1.0;
        assert!((wrap_tau(a) - 1.0).abs() < 1e-14);
    }

    #[test]
    fn wrap_pi_keeps_zero() {
        assert_eq!(wrap_pi(0.0), 0.0);
    }

    #[test]
    fn wrap_pi_pi_stays() {
        // π wraps to π (≤ π)
        assert!((wrap_pi(PI) - PI).abs() < 1e-15);
    }

    #[test]
    fn wrap_pi_just_over_pi_folds() {
        let result = wrap_pi(PI + 0.1);
        assert!((result - (-PI + 0.1)).abs() < 1e-14);
    }

    #[test]
    fn degree_radian_roundtrip() {
        for deg in [0.0, 45.0, 90.0, 180.0, 270.0, 360.0] {
            let roundtrip = to_deg(to_rad(deg));
            assert!((roundtrip - deg).abs() < 1e-12, "failed for {deg}");
        }
    }
}
