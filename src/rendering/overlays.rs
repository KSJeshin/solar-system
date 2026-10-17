use std::f32::consts::{PI, TAU};
use bevy::gizmos::config::GizmoConfigGroup;
use bevy::prelude::*;
use crate::astronomy::coordinates::{altitude_azimuth, observer_local_frame};
use crate::astronomy::model::body_state::BodyId;
use crate::astronomy::time::constants::{MOON_ASCENDING_NODE_J2000_RAD, MOON_INCLINATION_RAD};
use crate::astronomy::time::SimTime;
use crate::simulation::state::{ActiveModel, CurrentSimState};
use super::bodies::BodyMarker;
use super::scale::ScaleConfig;
use super::orientation::{
    BodyLinesVisible, EarthEqPlaneVisible, EclipticPlaneVisible, EquatorVisible,
    GeoGridVisible, HorizonVisible, InertialRefVisible, LunarNodesVisible, MoonPathVisible,
    OrbitsVisible, RotationAxesVisible, SunPathVisible,
    SunRaysVisible, ObserverVisible, ObserverLatDeg, ObserverLonDeg, TerminatorVisible,
    TropicsLatLinesVisible,
};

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
) {
    if !visible.0 { return; }
    let state     = &sim_state.0;
    // Use the time baked into sim_state (not the clock) so that the fraction f
    // and the body positions are always from the same evaluated instant — prevents
    // a one-frame inconsistency that caused the meridian to flash during fast scrubbing.
    let t_s       = state.time.seconds;
    let sun_pos   = scale.ecliptic_to_bevy(state.sun.position_m);
    let earth_pos = scale.ecliptic_to_bevy(state.earth.position_m);

    for (marker, transform) in bodies.iter() {
        let r     = transform.scale.x;
        // UV sphere poles are at ±Z mesh local; corrective Rx(−90°) in sync_body_transforms
        // makes rotation * Vec3::Z = world spin-north.
        let north = transform.rotation * Vec3::Z;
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
            if raw.length() > 0.01 { raw.normalize() } else { transform.rotation * Vec3::X }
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
        let north = transform.rotation * Vec3::Z;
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

/// Fixed inertial reference arrow from Earth pointing toward the vernal equinox (+X ecliptic).
/// This direction is fixed relative to the distant stars — it does not rotate with Earth
/// or change as Earth orbits the Sun. Used in L-02 to show that after one sidereal rotation
/// the meridian realigns to this arrow (stars), then ~4 min later realigns to the Sun.
pub fn draw_inertial_ref(
    mut gizmos: Gizmos,
    visible: Res<InertialRefVisible>,
    bodies: Query<(&BodyMarker, &Transform)>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
) {
    if !visible.0 { return; }
    let state = &sim_state.0;
    let earth_pos = scale.ecliptic_to_bevy(state.earth.position_m);

    let Some((_, earth_transform)) = bodies.iter().find(|(m, _)| m.0 == BodyId::Earth) else { return; };
    let earth_r = earth_transform.scale.x;

    // Vernal equinox: ecliptic +X → Bevy +X (ecliptic→Bevy permutation: x→x, y→z, z→-y)
    let inertial_dir = Vec3::X;
    let arrow_len = earth_r * 5.0;
    let color     = Color::srgba(0.55, 1.00, 0.72, 0.72); // teal-green
    let dim_color = Color::srgba(0.55, 1.00, 0.72, 0.30);

    // Shaft
    let tip  = earth_pos + inertial_dir * arrow_len;
    let base = earth_pos + inertial_dir * (earth_r * 1.1);
    gizmos.line(base, tip, color);

    // Arrowhead
    let head = earth_r * 0.35;
    let perp = inertial_dir.cross(Vec3::Y).normalize();
    gizmos.line(tip, tip - inertial_dir * head + perp * head * 0.4, color);
    gizmos.line(tip, tip - inertial_dir * head - perp * head * 0.4, color);

    // Small label ring at tip
    draw_ring(&mut gizmos, tip, inertial_dir, earth_r * 0.06, 10, color);

    // Faint back extension so direction is clear when looking from any angle
    gizmos.line(earth_pos - inertial_dir * (earth_r * 1.1),
                earth_pos - inertial_dir * (earth_r * 3.0), dim_color);
}

/// Tropic of Cancer, Tropic of Capricorn, Arctic Circle and Antarctic Circle on Earth.
/// Circle latitudes derive dynamically from Earth's current axial tilt.
pub fn draw_tropic_circles(
    mut gizmos: Gizmos,
    visible: Res<TropicsLatLinesVisible>,
    bodies: Query<(&BodyMarker, &Transform)>,
) {
    if !visible.0 { return; }
    let Some((_, earth)) = bodies.iter().find(|(m, _)| m.0 == BodyId::Earth) else { return; };
    let pos   = earth.translation;
    let north = earth.rotation * Vec3::Z;
    let r     = earth.scale.x * 1.004;
    let obliquity = north.angle_between(Vec3::Y); // angle between geographic north and ecliptic north (Bevy +Y)
    let polar_lat = std::f32::consts::FRAC_PI_2 - obliquity;
    draw_lat_circle(&mut gizmos, pos, north, r,  obliquity, Color::srgba(1.00, 0.82, 0.25, 0.55));
    draw_lat_circle(&mut gizmos, pos, north, r, -obliquity, Color::srgba(1.00, 0.82, 0.25, 0.55));
    draw_lat_circle(&mut gizmos, pos, north, r,  polar_lat, Color::srgba(0.48, 0.78, 1.00, 0.50));
    draw_lat_circle(&mut gizmos, pos, north, r, -polar_lat, Color::srgba(0.48, 0.78, 1.00, 0.50));
}

/// Latitude parallels (every 30°) and longitude meridians (every 30°) on Earth.
pub fn draw_geo_grid(
    mut gizmos: Gizmos,
    visible: Res<GeoGridVisible>,
    bodies: Query<(&BodyMarker, &Transform)>,
) {
    if !visible.0 { return; }
    let Some((_, earth)) = bodies.iter().find(|(m, _)| m.0 == BodyId::Earth) else { return; };
    let pos   = earth.translation;
    let north = earth.rotation * Vec3::Z;
    let r     = earth.scale.x * 1.004;
    let color = Color::srgba(0.70, 0.72, 0.88, 0.20);
    for lat_deg in [-60_i32, -30, 30, 60] {
        draw_lat_circle(&mut gizmos, pos, north, r, (lat_deg as f32).to_radians(), color);
    }
    for i in 0..12_u32 {
        let lon = (i as f32 / 12.0) * TAU;
        // Equatorial plane is XY in native mesh frame (north = Z); lon_dir must be ⊥ to north.
        let lon_dir = earth.rotation * Vec3::new(lon.cos(), lon.sin(), 0.0);
        draw_half_meridian(&mut gizmos, pos, north, lon_dir, r, 36, color);
    }
}

/// Filled disc marking the ecliptic plane (Earth's orbital plane around the Sun).
pub fn draw_ecliptic_plane(
    mut gizmos: Gizmos,
    visible: Res<EclipticPlaneVisible>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
) {
    if !visible.0 { return; }
    let state = &sim_state.0;
    let sun_pos = scale.ecliptic_to_bevy(state.sun.position_m);
    let orbit_r = ((state.earth.position_m - state.sun.position_m).length() * scale.display_per_m) as f32;
    // Ecliptic plane normal = Bevy +Y; in-plane basis: u=−Z, v=−X (from normal.cross(aux) chain)
    let u_dir = Vec3::new(0.0, 0.0, -1.0); // -Z
    let v_dir = Vec3::new(-1.0, 0.0, 0.0); // -X
    let fill_c = Color::srgba(0.55, 0.62, 0.92, 0.04);
    let ring_c  = Color::srgba(0.55, 0.62, 0.92, 0.32);
    const STEPS: u32 = 80;
    for i in 0..=STEPS {
        let t = (i as f32 / STEPS as f32) * 2.0 - 1.0;
        let half = (1.0 - t * t).sqrt() * orbit_r;
        let mid = sun_pos + v_dir * (t * orbit_r);
        gizmos.line(mid - u_dir * half, mid + u_dir * half, fill_c);
    }
    draw_ring(&mut gizmos, sun_pos, Vec3::Y, orbit_r, 72, ring_c);
}

/// Filled disc in Earth's equatorial plane, showing axial tilt relative to the ecliptic.
pub fn draw_earth_eq_plane(
    mut gizmos: Gizmos,
    visible: Res<EarthEqPlaneVisible>,
    bodies: Query<(&BodyMarker, &Transform)>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
) {
    if !visible.0 { return; }
    let state     = &sim_state.0;
    let earth_pos = scale.ecliptic_to_bevy(state.earth.position_m);
    let Some((_, earth_transform)) = bodies.iter().find(|(m, _)| m.0 == BodyId::Earth) else { return; };
    let north   = earth_transform.rotation * Vec3::Z;
    let earth_r = earth_transform.scale.x;
    let plane_r = earth_r * 4.5;
    // In-plane orthonormal basis derived from north (same recipe as draw_ring)
    let aux   = if north.dot(Vec3::X).abs() < 0.9 { Vec3::X } else { Vec3::Z };
    let u_dir = north.cross(aux).normalize();
    let v_dir = north.cross(u_dir).normalize();
    let fill_c = Color::srgba(0.28, 0.82, 0.52, 0.04);
    let ring_c  = Color::srgba(0.28, 0.82, 0.52, 0.25);
    const STEPS: u32 = 40;
    for i in 0..=STEPS {
        let t = (i as f32 / STEPS as f32) * 2.0 - 1.0;
        let half = (1.0 - t * t).sqrt() * plane_r;
        let mid = earth_pos + v_dir * (t * plane_r);
        gizmos.line(mid - u_dir * half, mid + u_dir * half, fill_c);
    }
    draw_ring(&mut gizmos, earth_pos, north, plane_r, 64, ring_c);
    draw_ring(&mut gizmos, earth_pos, north, earth_r * 1.004, 64, Color::srgba(0.28, 0.82, 0.52, 0.38));
}

/// Cross markers at the lunar nodes plus a filled disc of the lunar equatorial/orbital plane.
/// Orange (+) = ascending node, purple (+) = descending, amber disc = lunar orbital plane.
/// The Moon is tidally locked so its equatorial plane coincides with its orbital plane.
pub fn draw_lunar_nodes(
    mut gizmos: Gizmos,
    visible: Res<LunarNodesVisible>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
) {
    if !visible.0 { return; }
    let state     = &sim_state.0;
    let earth_pos = scale.ecliptic_to_bevy(state.earth.position_m);
    let moon_dist = ((state.moon.position_m - state.earth.position_m).length()
        * scale.display_per_m * scale.moon_distance_factor) as f32;
    let omega       = MOON_ASCENDING_NODE_J2000_RAD as f32;
    let node_dir    = Vec3::new(omega.cos(), 0.0, -omega.sin());
    let moon_normal = moon_orbit_normal_bevy();

    // ── Lunar equatorial / orbital plane (amber filled disc) ─────────────────
    let aux   = if moon_normal.dot(Vec3::X).abs() < 0.9 { Vec3::X } else { Vec3::Z };
    let u_dir = moon_normal.cross(aux).normalize();
    let v_dir = moon_normal.cross(u_dir).normalize();
    let fill_c = Color::srgba(0.92, 0.72, 0.22, 0.05);
    let ring_c = Color::srgba(0.92, 0.72, 0.22, 0.28);
    const STEPS: u32 = 40;
    for i in 0..=STEPS {
        let t = (i as f32 / STEPS as f32) * 2.0 - 1.0;
        let half = (1.0 - t * t).sqrt() * moon_dist;
        let mid  = earth_pos + v_dir * (t * moon_dist);
        gizmos.line(mid - u_dir * half, mid + u_dir * half, fill_c);
    }
    draw_ring(&mut gizmos, earth_pos, moon_normal, moon_dist, 64, ring_c);

    // ── Node crosses ─────────────────────────────────────────────────────────
    let tang       = moon_normal.cross(node_dir).normalize();
    let cross_size = moon_dist * 0.09;
    let asc_c  = Color::srgba(0.90, 0.58, 0.22, 0.85);
    let desc_c = Color::srgba(0.62, 0.45, 0.92, 0.85);
    let asc_pos  = earth_pos + node_dir * moon_dist;
    gizmos.line(asc_pos - tang * cross_size,        asc_pos + tang * cross_size,        asc_c);
    gizmos.line(asc_pos - moon_normal * cross_size, asc_pos + moon_normal * cross_size, asc_c);
    let desc_pos = earth_pos - node_dir * moon_dist;
    gizmos.line(desc_pos - tang * cross_size,        desc_pos + tang * cross_size,        desc_c);
    gizmos.line(desc_pos - moon_normal * cross_size, desc_pos + moon_normal * cross_size, desc_c);
}

/// Day/night terminator ring on Earth and Moon.
/// The terminator is the great circle perpendicular to the body→Sun vector.
pub fn draw_terminator(
    mut gizmos: Gizmos,
    visible: Res<TerminatorVisible>,
    bodies: Query<(&BodyMarker, &Transform)>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
) {
    if !visible.0 { return; }
    let state = &sim_state.0;
    let sun_pos = scale.ecliptic_to_bevy(state.sun.position_m);
    let earth_pos = scale.ecliptic_to_bevy(state.earth.position_m);
    let moon_offset = state.moon.position_m - state.earth.position_m;
    let moon_pos = earth_pos + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);

    for (marker, transform) in bodies.iter() {
        let (body_pos, ref_pos, color) = match marker.0 {
            BodyId::Earth => (earth_pos, sun_pos, Color::srgba(1.00, 0.95, 0.70, 0.85)),
            BodyId::Moon  => (moon_pos,  sun_pos, Color::srgba(0.72, 0.76, 0.92, 0.60)),
            BodyId::Sun   => continue,
        };
        let sun_dir = (ref_pos - body_pos).normalize_or_zero();
        if sun_dir.length_squared() < 0.1 { continue; }
        let r = transform.scale.x * 1.003;
        draw_ring(&mut gizmos, body_pos, sun_dir, r, 72, color);
    }
}

/// Parallel sun-ray lines showing sunlight direction striking Earth.
/// Drawn as a fan of 5 lines in the ecliptic plane, with arrowheads pointing
/// in the direction sunlight travels (Sun → Earth).
pub fn draw_sun_rays(
    mut gizmos: Gizmos,
    visible: Res<SunRaysVisible>,
    bodies: Query<(&BodyMarker, &Transform)>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
) {
    if !visible.0 { return; }
    let state = &sim_state.0;
    let sun_pos = scale.ecliptic_to_bevy(state.sun.position_m);
    let earth_pos = scale.ecliptic_to_bevy(state.earth.position_m);

    let Some((_, earth_transform)) = bodies.iter().find(|(m, _)| m.0 == BodyId::Earth) else { return; };
    let earth_r = earth_transform.scale.x;

    let ray_dir = (earth_pos - sun_pos).normalize(); // Sun→Earth direction
    let perp = if ray_dir.dot(Vec3::Y).abs() < 0.9 {
        ray_dir.cross(Vec3::Y).normalize()
    } else {
        ray_dir.cross(Vec3::Z).normalize()
    };

    let ray_start = earth_r * 5.0; // start N radii before Earth center (on Sun side)
    let ray_end   = earth_r * 0.5; // end just past Earth center (day side)
    let spread    = earth_r * 0.75;
    let ray_color = Color::srgba(1.00, 0.92, 0.45, 0.38);
    let head_color = Color::srgba(1.00, 0.92, 0.45, 0.60);
    let head_size = earth_r * 0.25;

    for i in -2_i32..=2 {
        let offset = perp * (i as f32 * spread);
        let start = earth_pos - ray_dir * ray_start + offset;
        let end   = earth_pos + ray_dir * ray_end   + offset;
        gizmos.line(start, end, ray_color);
        // arrowhead near the end
        let tip  = end;
        let back = tip - ray_dir * head_size;
        let wing = perp * (head_size * 0.4);
        gizmos.line(tip, back + wing,  head_color);
        gizmos.line(tip, back - wing,  head_color);
    }
}

/// Small surface marker on Earth showing a geographic observer position.
/// Rotates with Earth, drawn as a yellow cross on the surface.
pub fn draw_observer(
    mut gizmos: Gizmos,
    visible: Res<ObserverVisible>,
    observer_lat: Res<ObserverLatDeg>,
    observer_lon: Res<ObserverLonDeg>,
    bodies: Query<(&BodyMarker, &Transform)>,
) {
    if !visible.0 { return; }
    let Some((_, earth_transform)) = bodies.iter().find(|(m, _)| m.0 == BodyId::Earth) else { return; };
    let earth_pos = earth_transform.translation;
    let earth_r   = earth_transform.scale.x;

    let lat = (observer_lat.0 as f32).to_radians();
    let lon = (observer_lon.0 as f32).to_radians();

    // Body-fixed unit vector: +Z = north pole (UV sphere native), +X = prime meridian at equator
    let body_dir = Vec3::new(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin());
    let world_dir = earth_transform.rotation * body_dir;
    let surface = earth_pos + world_dir * (earth_r * 1.006);

    // Small ring (dot) plus cross arms on the surface
    let arm = earth_r * 0.08;
    let north = earth_transform.rotation * Vec3::Z;
    let right = world_dir.cross(north).normalize_or_zero();
    let up    = world_dir.cross(right).normalize_or_zero();
    let yellow = Color::srgb(1.00, 0.88, 0.15);
    gizmos.line(surface - right * arm, surface + right * arm, yellow);
    gizmos.line(surface - up    * arm, surface + up    * arm, yellow);
    draw_ring(&mut gizmos, surface, world_dir, earth_r * 0.035, 12, yellow);
}

/// Horizon circle at the observer's location on Earth, plus N/E/S/W direction spokes.
pub fn draw_horizon(
    mut gizmos: Gizmos,
    visible: Res<HorizonVisible>,
    frame: Res<crate::camera::controller::SurfaceWorldFrame>,
) {
    if !visible.0 || frame.earth_r < 1e-6 {
        return;
    }
    let ring_r = frame.earth_r * 0.35;
    draw_ring(&mut gizmos, frame.position, frame.zenith, ring_r, 72, Color::srgba(0.30, 0.85, 0.55, 0.45));

    let spoke = frame.earth_r * 0.08;
    let n_tip = frame.position + frame.north * ring_r;
    let e_tip = frame.position + frame.east * ring_r;
    let s_tip = frame.position - frame.north * ring_r;
    let w_tip = frame.position - frame.east * ring_r;
    gizmos.line(n_tip, n_tip + frame.north * spoke, Color::srgb(0.4, 0.5, 1.0));
    gizmos.line(e_tip, e_tip + frame.east * spoke, Color::srgb(1.0, 0.9, 0.2));
    gizmos.line(s_tip, s_tip - frame.north * spoke, Color::srgb(1.0, 0.4, 0.3));
    gizmos.line(w_tip, w_tip - frame.east * spoke, Color::srgb(1.0, 0.6, 0.2));
}

/// Sun and Moon sky-path arcs sampled ±12 h around the current time.
pub fn draw_body_paths(
    mut gizmos: Gizmos,
    sun_path_visible: Res<SunPathVisible>,
    moon_path_visible: Res<MoonPathVisible>,
    frame: Res<crate::camera::controller::SurfaceWorldFrame>,
    sim_state: Res<CurrentSimState>,
    active_model: Res<ActiveModel>,
    lat_deg: Res<ObserverLatDeg>,
    lon_deg: Res<ObserverLonDeg>,
) {
    if (!sun_path_visible.0 && !moon_path_visible.0) || frame.earth_r < 1e-6 {
        return;
    }
    let arc_r = frame.earth_r * 2.2;
    let t0 = sim_state.0.time.seconds;

    for i in 0..=12_i32 {
        let dt = (i - 6) as f64 * 7200.0; // 13 samples: -12h … +12h in 2h steps
        let t = SimTime::from_seconds(t0 + dt);
        let s = active_model.0.evaluate(t);

        let (zen, nor, eas) = observer_local_frame(lat_deg.0, lon_deg.0, s.earth.orientation);

        // Convert ecliptic frame vectors to Bevy world frame (x,y,z)_ecl → (x,z,-y)_bevy
        let zenith_b = Vec3::new(zen.x as f32,  zen.z as f32, -zen.y as f32);
        let north_b  = Vec3::new(nor.x as f32,  nor.z as f32, -nor.y as f32);
        let east_b   = Vec3::new(eas.x as f32,  eas.z as f32, -eas.y as f32);

        if sun_path_visible.0 {
            let sun_dir_ecl = (s.sun.position_m - s.earth.position_m).normalize();
            let (alt, az) = altitude_azimuth(sun_dir_ecl, zen, nor, eas);
            if alt > -5.0 {
                let yaw = az.to_radians() as f32;
                let pitch = alt.to_radians() as f32;
                let dir = north_b * pitch.cos() * yaw.cos()
                    + east_b * pitch.cos() * yaw.sin()
                    + zenith_b * pitch.sin();
                let pt = frame.position + dir.normalize() * arc_r;
                let dot_r = arc_r * 0.04;
                let alpha = if alt > 0.0 { 0.7_f32 } else { 0.2_f32 };
                draw_small_dot(&mut gizmos, pt, dir.normalize(), dot_r, Color::srgba(1.0, 0.7, 0.15, alpha));
            }
        }

        if moon_path_visible.0 {
            let moon_dir_ecl = (s.moon.position_m - s.earth.position_m).normalize();
            let (alt, az) = altitude_azimuth(moon_dir_ecl, zen, nor, eas);
            if alt > -5.0 {
                let yaw = az.to_radians() as f32;
                let pitch = alt.to_radians() as f32;
                let dir = north_b * pitch.cos() * yaw.cos()
                    + east_b * pitch.cos() * yaw.sin()
                    + zenith_b * pitch.sin();
                let pt = frame.position + dir.normalize() * arc_r;
                let dot_r = arc_r * 0.04;
                let alpha = if alt > 0.0 { 0.7_f32 } else { 0.2_f32 };
                draw_small_dot(&mut gizmos, pt, dir.normalize(), dot_r, Color::srgba(0.55, 0.65, 0.95, alpha));
            }
        }
    }
}

/// Draw a small dot (flat ring) at a sky position for body path markers.
fn draw_small_dot(gizmos: &mut Gizmos, center: Vec3, normal: Vec3, radius: f32, color: Color) {
    draw_ring(gizmos, center, normal, radius, 8, color);
}

fn draw_lat_circle(gizmos: &mut Gizmos, center: Vec3, north: Vec3, body_r: f32, lat_rad: f32, color: Color) {
    let circle_center = center + north * (body_r * lat_rad.sin());
    let circle_r = (body_r * lat_rad.cos()).abs();
    if circle_r < 0.001 { return; }
    draw_ring(gizmos, circle_center, north, circle_r, 64, color);
}

fn draw_half_meridian(gizmos: &mut Gizmos, pos: Vec3, north: Vec3, lon_dir: Vec3, body_r: f32, segs: u32, color: Color) {
    for i in 0..segs {
        let t0 = i as f32 / segs as f32 * PI;
        let t1 = (i + 1) as f32 / segs as f32 * PI;
        gizmos.line(
            pos + north * t0.cos() * body_r + lon_dir * t0.sin() * body_r,
            pos + north * t1.cos() * body_r + lon_dir * t1.sin() * body_r,
            color,
        );
    }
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
