use std::f64::consts::TAU;

use bevy::math::DVec3;

use crate::astronomy::coordinates::orbital_to_ecliptic;
use crate::astronomy::orbit::elements::CircularElements;
use crate::astronomy::time::SimTime;

/// Compute the orbital angle (in the orbital plane, from ascending node) at time `t`.
///
/// theta(t) = theta0 + 2π · (t − t0) / T
pub fn circular_angle(elements: &CircularElements, t: SimTime) -> f64 {
    elements.theta0_rad + TAU * (t.seconds - elements.epoch.seconds) / elements.period_s
}

/// Compute the position in the ecliptic frame (metres) for a circular orbit at time `t`.
/// The orbit is centred on the parent body (origin = parent body position).
pub fn circular_position(elements: &CircularElements, t: SimTime) -> DVec3 {
    let theta = circular_angle(elements, t);
    let r = elements.radius_m;
    let pos_orbital = DVec3::new(r * theta.cos(), r * theta.sin(), 0.0);
    orbital_to_ecliptic(pos_orbital, elements.omega_rad, elements.inclination_rad)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astronomy::time::constants::AU_M;

    fn earth_elements() -> CircularElements {
        CircularElements {
            radius_m: AU_M,
            period_s: 365.25636 * 86_400.0,
            omega_rad: 0.0,
            inclination_rad: 0.0,
            theta0_rad: 0.0,
            epoch: SimTime::EPOCH,
        }
    }

    #[test]
    fn quarter_cycle_positions_form_square() {
        let el = earth_elements();
        let t_quarter = SimTime::from_seconds(el.period_s / 4.0);
        let t_half = SimTime::from_seconds(el.period_s / 2.0);
        let t_3q = SimTime::from_seconds(el.period_s * 3.0 / 4.0);

        let p0 = circular_position(&el, SimTime::EPOCH);
        let p1 = circular_position(&el, t_quarter);
        let p2 = circular_position(&el, t_half);
        let p3 = circular_position(&el, t_3q);

        let r = AU_M;
        let tol = r * 1e-12;

        // t=0: (r, 0, 0)
        assert!((p0.x - r).abs() < tol, "p0.x: {}", p0.x);
        assert!(p0.y.abs() < tol);

        // t=T/4: (0, r, 0)
        assert!(p1.x.abs() < tol);
        assert!((p1.y - r).abs() < tol);

        // t=T/2: (-r, 0, 0)
        assert!((p2.x + r).abs() < tol);
        assert!(p2.y.abs() < tol);

        // t=3T/4: (0, -r, 0)
        assert!(p3.x.abs() < tol);
        assert!((p3.y + r).abs() < tol);
    }

    #[test]
    fn one_full_period_returns_to_start() {
        let el = earth_elements();
        let t_full = SimTime::from_seconds(el.period_s);
        let p0 = circular_position(&el, SimTime::EPOCH);
        let p1 = circular_position(&el, t_full);
        let tol = AU_M * 1e-12;
        assert!((p1 - p0).length() < tol);
    }

    #[test]
    fn inclined_orbit_has_z_component_at_quarter() {
        let mut el = earth_elements();
        el.inclination_rad = 5.145_f64.to_radians();
        let t_quarter = SimTime::from_seconds(el.period_s / 4.0);
        let pos = circular_position(&el, t_quarter);
        // At quarter period (90° from ascending node), Z should be > 0
        assert!(pos.z > 0.0, "z = {}", pos.z);
    }
}
