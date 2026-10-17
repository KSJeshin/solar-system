use std::f32::consts::{PI, TAU};
use bevy::gizmos::config::GizmoConfigGroup;
use bevy::prelude::*;
use crate::astronomy::model::body_state::BodyId;
use crate::astronomy::time::constants::{MOON_ASCENDING_NODE_J2000_RAD, MOON_INCLINATION_RAD};
use crate::simulation::clock::MasterClock;
use crate::simulation::state::CurrentSimState;
use super::bodies::BodyMarker;
use super::scale::ScaleConfig;
use super::orientation::{BodyLinesVisible, EquatorVisible, OrbitsVisible, RotationAxesVisible};

pub fn draw_orbit_trails(
    mut gizmos: Gizmos,
    orbits_visible: Res<OrbitsVisible>,
    body_lines_visible: Res<BodyLinesVisible>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
) {
    let show_orbits = orbits_visible.0;
    let show_lines  = body_lines_visible.0;
    if !show_orbits && !show_lines { return; }

    let state = &sim_state.0;

    let sun_pos     = scale.ecliptic_to_bevy(state.sun.position_m);
    let earth_pos   = scale.ecliptic_to_bevy(state.earth.position_m);
    let moon_offset = state.moon.position_m - state.earth.position_m;
    let moon_pos    = earth_pos
        + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);

    // ── Body lines ────────────────────────────────────────────────────────────
    if show_lines {
        gizmos.line(earth_pos, sun_pos,
            Color::srgba(1.00, 0.88, 0.35, 0.22)); // Earth-Sun
        gizmos.line(earth_pos, moon_pos,
            Color::srgba(0.62, 0.62, 0.80, 0.28)); // Earth-Moon
    }

    if !show_orbits { return; }

    // ── Earth orbit (ecliptic plane, normal = +Y) ─────────────────────────────
    let earth_r      = (state.earth.position_m - state.sun.position_m).length();
    let earth_r_disp = (earth_r * scale.display_per_m) as f32;
    draw_ring(&mut gizmos, sun_pos, Vec3::Y, earth_r_disp, 72,
        Color::srgba(0.30, 0.48, 0.82, 0.30));
    draw_orbit_arrow(&mut gizmos, sun_pos, Vec3::Y, earth_r_disp,
        PI * 0.75, Color::srgba(0.40, 0.58, 0.92, 0.70));

    // ── Moon orbit (tilted 5.145°, ascending node Ω J2000.0) ─────────────────
    let moon_r      = (state.moon.position_m - state.earth.position_m).length();
    let moon_r_disp = (moon_r * scale.display_per_m * scale.moon_distance_factor) as f32;
    let moon_normal = moon_orbit_normal_bevy();
    draw_ring(&mut gizmos, earth_pos, moon_normal, moon_r_disp, 72,
        Color::srgba(0.50, 0.50, 0.68, 0.25));
    draw_orbit_arrow(&mut gizmos, earth_pos, moon_normal, moon_r_disp,
        PI * 0.75, Color::srgba(0.60, 0.60, 0.78, 0.65));
}

/// Moon orbital plane normal in Bevy world space at J2000.0.
///
/// Ecliptic frame: normal = R_z(Ω) · R_x(i) · Z_ecl
///   = (sin i · sin Ω,  −sin i · cos Ω,  cos i)_ecl
/// After ecliptic→Bevy permutation (x,y,z)_ecl → (x, z, −y)_bevy:
///   = (sin i · sin Ω,  cos i,  sin i · cos Ω)_bevy
fn moon_orbit_normal_bevy() -> Vec3 {
    let i     = MOON_INCLINATION_RAD as f32;
    let omega = MOON_ASCENDING_NODE_J2000_RAD as f32;
    Vec3::new(i.sin() * omega.sin(), i.cos(), i.sin() * omega.cos())
}

/// Draw the spin axis for each body: north half in blue, south half in orange-red.
/// Uses normal depth test so the sphere occludes the interior and the axis stubs
/// protrude from each pole, giving the clear visual of a line passing through the body.
pub fn draw_rotation_axes(
    mut gizmos: Gizmos,
    visible: Res<RotationAxesVisible>,
    bodies: Query<(&BodyMarker, &Transform)>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    clock: Res<MasterClock>,
) {
    if !visible.0 { return; }
    let state     = &sim_state.0;
    let t_s       = clock.sim_time.seconds; // simulation seconds from J2000.0 (f64)
    let sun_pos   = scale.ecliptic_to_bevy(state.sun.position_m);
    let earth_pos = scale.ecliptic_to_bevy(state.earth.position_m);

    for (marker, transform) in bodies.iter() {
        let r     = transform.scale.x;
        let north = transform.rotation * Vec3::Y; // fixed spin-north in Bevy world space
        let len   = r * 3.5;
        let pos   = transform.translation;

        let n_tip = pos + north * len;
        let s_tip = pos - north * len;

        gizmos.line(pos, n_tip, Color::srgb(0.45, 0.65, 1.00)); // north: blue
        gizmos.line(pos, s_tip, Color::srgb(1.00, 0.42, 0.28)); // south: orange-red
        draw_ring(&mut gizmos, n_tip, north, r * 0.12, 12, Color::srgb(0.55, 0.72, 1.00));
        draw_ring(&mut gizmos, s_tip, north, r * 0.12, 12, Color::srgb(1.00, 0.50, 0.35));

        // Noon meridian: body-fixed half arc that rotates with the body and faces the
        // Sun when the day fraction = 0.5 (local noon). Computed by projecting the
        // sub-solar direction onto the equatorial plane, then rotating it backward by
        // the elapsed fraction of the current day past noon — giving a direction that
        // co-rotates with the body and aligns to the Sun at noon.
        let ref_pos = match marker.0 {
            BodyId::Sun => earth_pos, // Sun uses sub-Earth reference
            _           => sun_pos,
        };
        let ref_dir = (ref_pos - pos).normalize();
        let sun_eq  = {
            let raw = ref_dir - north * ref_dir.dot(north);
            if raw.length() > 0.01 { raw.normalize() } else { transform.rotation * Vec3::Z }
        };
        // Moon is tidally locked: body +X in Bevy space always faces Earth (guaranteed by
        // tidal_lock_orientation). Use that direction directly — no time formula needed.
        // Earth and Sun use the time-based noon formula calibrated to their solar day.
        let eq_dir = match marker.0 {
            BodyId::Moon => transform.rotation * Vec3::X, // sub-Earth, body-fixed
            _ => {
                let solar_day_s: f64 = match marker.0 {
                    BodyId::Earth => 86_400.0,
                    BodyId::Sun   => 25.38 * 86_400.0, // Carrington rotation
                    BodyId::Moon  => unreachable!(),
                };
                let f          = (t_s / solar_day_s).fract() as f32;
                let phase_corr = if matches!(marker.0, BodyId::Earth) { PI } else { 0.0 };
                Quat::from_axis_angle(north, TAU * (f - 0.5) + phase_corr) * sun_eq
            }
        };

        let mr = r * 1.003;
        let pm_color = Color::srgba(0.82, 0.82, 0.72, 0.38);
        const PM_SEGS: u32 = 36;
        for i in 0..PM_SEGS {
            let t0 = i as f32 / PM_SEGS as f32 * PI;
            let t1 = (i + 1) as f32 / PM_SEGS as f32 * PI;
            gizmos.line(
                pos + north * t0.cos() * mr + eq_dir * t0.sin() * mr,
                pos + north * t1.cos() * mr + eq_dir * t1.sin() * mr,
                pm_color,
            );
        }
    }
}

/// Draw the equatorial circle for each body.
/// Uses the default gizmo group (normal depth test) so only the front-facing arc is
/// visible — the back half is occluded by the sphere mesh.
pub fn draw_equators(
    mut gizmos: Gizmos,
    visible: Res<EquatorVisible>,
    bodies: Query<(&BodyMarker, &Transform)>,
) {
    if !visible.0 { return; }
    for (marker, transform) in bodies.iter() {
        let r     = transform.scale.x;
        let north = transform.rotation * Vec3::Y;
        let eq_r  = r * 1.003; // slightly outside surface to avoid z-fighting
        let color = match marker.0 {
            BodyId::Sun   => Color::srgba(1.00, 0.85, 0.30, 0.28),
            BodyId::Earth => Color::srgba(0.25, 0.82, 0.48, 0.32),
            BodyId::Moon  => Color::srgba(0.70, 0.70, 0.78, 0.25),
        };
        draw_ring(&mut gizmos, transform.translation, north, eq_r, 64, color);
    }
}

/// Arrowhead on an orbit circle at `angle`, pointing in the direction of increasing angle.
fn draw_orbit_arrow(
    gizmos: &mut Gizmos,
    center: Vec3,
    normal: Vec3,
    radius: f32,
    angle: f32,
    color: Color,
) {
    let aux   = if normal.dot(Vec3::X).abs() < 0.9 { Vec3::X } else { Vec3::Z };
    let u_dir = normal.cross(aux).normalize();
    let v_dir = normal.cross(u_dir).normalize();

    let tip  = center + u_dir * angle.cos() * radius + v_dir * angle.sin() * radius;
    let tang = (-u_dir * angle.sin() + v_dir * angle.cos()).normalize(); // direction of motion
    let radial = (u_dir * angle.cos() + v_dir * angle.sin()).normalize(); // outward radial

    let wing = radius * 0.09;
    gizmos.line(tip, tip - tang * wing + radial * wing * 0.45, color);
    gizmos.line(tip, tip - tang * wing - radial * wing * 0.45, color);
}

/// Ring (circle) perpendicular to `normal`, generic over gizmo config group.
fn draw_ring<T: GizmoConfigGroup>(
    gizmos: &mut Gizmos<T>,
    center: Vec3,
    normal: Vec3,
    radius: f32,
    segs: u32,
    color: Color,
) {
    let aux = if normal.dot(Vec3::X).abs() < 0.9 { Vec3::X } else { Vec3::Z };
    let u = normal.cross(aux).normalize() * radius;
    let v = normal.cross(u).normalize() * radius;
    for i in 0..segs {
        let t0 = i as f32 / segs as f32 * TAU;
        let t1 = (i + 1) as f32 / segs as f32 * TAU;
        gizmos.line(
            center + u * t0.cos() + v * t0.sin(),
            center + u * t1.cos() + v * t1.sin(),
            color,
        );
    }
}
