use std::ops::{Add, Sub};

use super::constants::{SECONDS_PER_DAY, SECONDS_PER_JULIAN_YEAR};

/// Seconds from J2000.0 epoch (2000 Jan 1, 12:00:00 TT).
/// Positive = after epoch; negative = before epoch.
/// All simulation state derives from this value — never from accumulated frame deltas.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct SimTime {
    pub seconds: f64,
}

impl SimTime {
    /// J2000.0 reference epoch (t = 0).
    pub const EPOCH: Self = Self { seconds: 0.0 };

    pub fn from_seconds(s: f64) -> Self {
        Self { seconds: s }
    }
    pub fn from_days(d: f64) -> Self {
        Self { seconds: d * SECONDS_PER_DAY }
    }
    pub fn from_julian_years(y: f64) -> Self {
        Self { seconds: y * SECONDS_PER_JULIAN_YEAR }
    }

    pub fn days(self) -> f64 {
        self.seconds / SECONDS_PER_DAY
    }
    pub fn julian_years(self) -> f64 {
        self.seconds / SECONDS_PER_JULIAN_YEAR
    }

    /// Julian Day Number corresponding to this SimTime.
    pub fn to_jd(self) -> f64 {
        2_451_545.0 + self.days()
    }

    /// Decimal year corresponding to this SimTime (e.g. 2025.5 for mid-2025).
    pub fn decimal_year(self) -> f64 {
        2000.0 + self.julian_years()
    }

    /// ΔT = TT − UT (seconds) at this SimTime, from the IAU/USNO polynomial.
    pub fn delta_t(self) -> f64 {
        super::constants::delta_t_seconds(self.decimal_year())
    }
}

impl Add<f64> for SimTime {
    type Output = Self;
    fn add(self, rhs: f64) -> Self {
        Self { seconds: self.seconds + rhs }
    }
}

impl Sub<f64> for SimTime {
    type Output = Self;
    fn sub(self, rhs: f64) -> Self {
        Self { seconds: self.seconds - rhs }
    }
}

/// Returns elapsed seconds between two times (lhs - rhs).
impl Sub for SimTime {
    type Output = f64;
    fn sub(self, rhs: Self) -> f64 {
        self.seconds - rhs.seconds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_is_zero() {
        assert_eq!(SimTime::EPOCH.seconds, 0.0);
    }

    #[test]
    fn round_trip_days() {
        let d = 365.25;
        let t = SimTime::from_days(d);
        assert!((t.days() - d).abs() < 1e-12);
    }

    #[test]
    fn round_trip_julian_years() {
        let y = 1.5;
        let t = SimTime::from_julian_years(y);
        assert!((t.julian_years() - y).abs() < 1e-12);
    }

    #[test]
    fn jd_at_epoch() {
        assert!((SimTime::EPOCH.to_jd() - 2_451_545.0).abs() < 1e-9);
    }

    #[test]
    fn add_sub_seconds_are_inverse() {
        let t = SimTime::from_days(100.0);
        let delta = 3600.0_f64;
        let t2 = t + delta;
        let t_back = t2 - delta;
        assert!((t_back.seconds - t.seconds).abs() < 1e-12);
    }

    #[test]
    fn deterministic_forward_reverse() {
        let t0 = SimTime::EPOCH;
        let step = 86_400.0 * 365.25;
        let t1 = t0 + step;
        let t_back = t1 - step;
        assert!((t_back.seconds - t0.seconds).abs() < 1e-9);
    }
}
