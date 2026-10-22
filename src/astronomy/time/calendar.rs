use super::sim_time::SimTime;

/// Gregorian calendar date (proleptic) decoded from a SimTime.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    /// Fractional seconds within the minute.
    pub second: f64,
}

impl CalendarDate {
    /// J2000.0 epoch as a calendar date.
    pub const J2000: Self = Self {
        year: 2000,
        month: 1,
        day: 1,
        hour: 12,
        minute: 0,
        second: 0.0,
    };
}

/// Convert a Julian Day Number to a proleptic Gregorian calendar date.
/// Algorithm from Jean Meeus "Astronomical Algorithms" Ch. 7.
pub fn jd_to_gregorian(jd: f64) -> CalendarDate {
    let jd_shifted = jd + 0.5;
    let z = jd_shifted.floor() as i64;
    let f = jd_shifted.fract();

    let a: i64 = if z < 2_299_161 {
        z
    } else {
        let alpha = ((z as f64 - 1_867_216.25) / 36_524.25).floor() as i64;
        z + 1 + alpha - alpha / 4
    };

    let b = a + 1524;
    let c = ((b as f64 - 122.1) / 365.25).floor() as i64;
    let d = (365.25 * c as f64).floor() as i64;
    let e = ((b - d) as f64 / 30.600_1).floor() as i64;

    let day = (b - d - (30.600_1 * e as f64).floor() as i64) as u32;
    let month = if e < 14 { e - 1 } else { e - 13 } as u32;
    let year = if month > 2 { c - 4716 } else { c - 4715 } as i32;

    let total_hours = f * 24.0;
    let hour = total_hours.floor() as u32;
    let remaining_min = (total_hours - hour as f64) * 60.0;
    let minute = remaining_min.floor() as u32;
    let second = (remaining_min - minute as f64) * 60.0;

    CalendarDate { year, month, day, hour, minute, second }
}

/// Convert a SimTime (TT) to a Gregorian calendar date in TT (internal simulation scale).
pub fn sim_time_to_date(t: SimTime) -> CalendarDate {
    jd_to_gregorian(t.to_jd())
}

/// Convert a SimTime (TT) to a UTC Gregorian calendar date for user-facing display.
/// Applies TT − UTC = 69.184 s (32.184 s + 37 leap seconds since 2017-01-01).
/// Accurate for post-2017 dates; earlier dates are off by a few seconds (fewer leap seconds).
pub fn sim_time_to_utc_date(t: SimTime) -> CalendarDate {
    use super::constants::TT_MINUS_UTC_S;
    let utc_jd = 2_451_545.0 + (t.seconds - TT_MINUS_UTC_S) / 86_400.0;
    jd_to_gregorian(utc_jd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn j2000_epoch_decodes_correctly() {
        let date = sim_time_to_date(SimTime::EPOCH);
        assert_eq!(date.year, 2000);
        assert_eq!(date.month, 1);
        assert_eq!(date.day, 1);
        assert_eq!(date.hour, 12);
        assert_eq!(date.minute, 0);
        assert!(date.second.abs() < 0.01);
    }

    #[test]
    fn one_day_later() {
        let t = SimTime::from_days(1.0);
        let date = sim_time_to_date(t);
        assert_eq!(date.year, 2000);
        assert_eq!(date.month, 1);
        assert_eq!(date.day, 2);
        assert_eq!(date.hour, 12);
    }

    #[test]
    fn one_julian_year_later() {
        // J2000.0 + 365.25 days. Year 2000 is a leap year (366 days), so 365.25 days
        // from 2000-01-01 noon lands on 2000-12-31 18:00, not 2001-01-01.
        let t = SimTime::from_julian_years(1.0);
        let date = sim_time_to_date(t);
        assert_eq!(date.year, 2000);
        assert_eq!(date.month, 12);
        assert_eq!(date.day, 31);
        assert_eq!(date.hour, 18);
    }
}
