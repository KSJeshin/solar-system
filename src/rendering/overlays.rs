use std::f32::consts::{PI, TAU};
use bevy::gizmos::config::{GizmoConfigGroup, GizmoConfigStore};
use bevy::prelude::*;
use bevy::render::view::RenderLayers;
use bevy::window::PrimaryWindow;
use crate::astronomy::coordinates::{altitude_azimuth, observer_local_frame};
use crate::astronomy::model::body_state::BodyId;
use crate::camera::controller::{MainCamera, SurfaceWindowActive};
use crate::astronomy::time::constants::{
    EARTH_MEAN_LONGITUDE_J2000_RAD, EARTH_SEMI_MAJOR_AXIS_M, EARTH_SIDEREAL_YEAR_S,
    EARTH_ARG_PERIAPSIS_RAD,
    MOON_SEMI_MAJOR_AXIS_M, MOON_ECCENTRICITY,
};
use crate::astronomy::time::SimTime;
use bevy::math::DVec3;
use crate::simulation::SimModelKind;
use crate::simulation::state::{ActiveModel, CurrentSimState};
use super::bodies::BodyMarker;
use super::scale::ScaleConfig;
use super::orientation::{
    BodyLinesVisible, EarthEqPlaneVisible, EclipticPlaneVisible, EclipseShadowsVisible,
    EquatorVisible, GeoGridVisible, HorizonVisible, InertialRefVisible, LunarNodesVisible,
    MonthLabel, MonthLabelsVisible, MoonPathVisible, OrbitsVisible, RotationAxesVisible,
    SunPathVisible, SunRaysVisible, ObserverVisible, ObserverLatDeg, ObserverLonDeg,
    TerminatorVisible, TropicsLatLinesVisible,
};
use crate::information::CurrentEclipseData;
use crate::experiment::ExperimentOverrides;

pub fn draw_orbit_trails(
    mut gizmos: Gizmos,
    orbits_visible: Res<OrbitsVisible>,
    body_lines_visible: Res<BodyLinesVisible>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    model_kind: Res<SimModelKind>,
    overrides: Res<ExperimentOverrides>,
    segs: Res<crate::rendering::performance::GizmoSegments>,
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

    let realistic = *model_kind == SimModelKind::Realistic;

    // ── Earth orbit ───────────────────────────────────────────────────────────
    if realistic {
        // Keplerian ellipse: ω = argument of periapsis in the ecliptic plane.
        // Ecliptic periapsis direction (cos ω, sin ω, 0) → Bevy (x, z=0, -y) = (cos ω, 0, -sin ω).
        let w = EARTH_ARG_PERIAPSIS_RAD as f32;
        let a = (EARTH_SEMI_MAJOR_AXIS_M * scale.display_per_m) as f32;
        let e = overrides.eccentricity as f32;
        let peri_dir  = Vec3::new( w.cos(), 0.0, -w.sin());
        let minor_dir = Vec3::new(-w.sin(), 0.0, -w.cos()); // CCW from above (+Y) in ecliptic XZ plane
        draw_ellipse_orbit(&mut gizmos, sun_pos, peri_dir, minor_dir, a, e, segs.orbit_major,
            Color::srgba(0.30, 0.48, 0.82, 0.30));
        draw_ellipse_arrow(&mut gizmos, sun_pos, peri_dir, minor_dir, a, e, PI * 0.75,
            Color::srgba(0.40, 0.58, 0.92, 0.70));
    } else {
        let earth_r      = (state.earth.position_m - state.sun.position_m).length();
        let earth_r_disp = (earth_r * scale.display_per_m) as f32;
        draw_ring(&mut gizmos, sun_pos, Vec3::Y, earth_r_disp, segs.orbit_major,
            Color::srgba(0.30, 0.48, 0.82, 0.30));
        draw_orbit_arrow(&mut gizmos, sun_pos, Vec3::Y, earth_r_disp,
            PI * 0.75, Color::srgba(0.40, 0.58, 0.92, 0.70));
    }

    // ── Moon orbit ────────────────────────────────────────────────────────────
    if realistic {
        // Full 3-D Keplerian ellipse from Ω (ascending node), i (inclination), ω (arg periapsis).
        let big_w = state.moon_omega_rad as f32;
        let incl  = overrides.moon_inclination_rad() as f32;
        let w     = state.moon_arg_periapsis_rad as f32;
        let a     = (MOON_SEMI_MAJOR_AXIS_M * scale.display_per_m * scale.moon_distance_factor) as f32;
        let e     = MOON_ECCENTRICITY as f32;

        let (cos_w, sin_w) = (w.cos(), w.sin());
        let (cos_bw, sin_bw) = (big_w.cos(), big_w.sin());
        let (cos_i, sin_i) = (incl.cos(), incl.sin());

        // Periapsis unit vector in ecliptic frame, mapped to Bevy (x_ecl, y_ecl, z_ecl) → (x, z, -y)
        let px_e = cos_w * cos_bw - sin_w * cos_i * sin_bw;
        let py_e = cos_w * sin_bw + sin_w * cos_i * cos_bw;
        let pz_e = sin_w * sin_i;
        let peri_dir = Vec3::new(px_e, pz_e, -py_e).normalize();

        // Minor axis unit vector in ecliptic frame, mapped to Bevy
        let mx_e = -sin_w * cos_bw - cos_w * cos_i * sin_bw;
        let my_e = -sin_w * sin_bw + cos_w * cos_i * cos_bw;
        let mz_e =  cos_w * sin_i;
        let minor_dir = Vec3::new(mx_e, mz_e, -my_e).normalize();

        draw_ellipse_orbit(&mut gizmos, earth_pos, peri_dir, minor_dir, a, e, segs.orbit_minor,
            Color::srgba(0.50, 0.50, 0.68, 0.25));
        draw_ellipse_arrow(&mut gizmos, earth_pos, peri_dir, minor_dir, a, e, PI * 0.75,
            Color::srgba(0.60, 0.60, 0.78, 0.65));
    } else {
        let moon_r      = (state.moon.position_m - state.earth.position_m).length();
        let moon_r_disp = (moon_r * scale.display_per_m * scale.moon_distance_factor) as f32;
        let moon_normal = moon_orbit_normal_bevy(overrides.moon_inclination_rad() as f32, state.moon_omega_rad as f32);
        draw_ring(&mut gizmos, earth_pos, moon_normal, moon_r_disp, segs.orbit_minor,
            Color::srgba(0.50, 0.50, 0.68, 0.25));
        draw_orbit_arrow(&mut gizmos, earth_pos, moon_normal, moon_r_disp,
            PI * 0.75, Color::srgba(0.60, 0.60, 0.78, 0.65));
    }
}

/// Moon orbital plane normal in Bevy world space given inclination `i` and ascending node `omega` (radians).
///
/// Ecliptic frame: normal = R_z(Ω) · R_x(i) · Z_ecl
///   = (sin i · sin Ω,  −sin i · cos Ω,  cos i)_ecl
/// After ecliptic→Bevy permutation (x,y,z)_ecl → (x, z, −y)_bevy:
///   = (sin i · sin Ω,  cos i,  sin i · cos Ω)_bevy
fn moon_orbit_normal_bevy(i: f32, omega: f32) -> Vec3 {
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

/// Reposition the ecliptic plane transparent disc mesh each frame.
/// The mesh is a unit Circle in local XY (normal = +Z); scale encodes the semi-axes,
/// rotation maps local axes to the orbital plane directions in Bevy world space.
pub fn update_ecliptic_plane_mesh(
    visible: Res<EclipticPlaneVisible>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    model_kind: Res<SimModelKind>,
    overrides: Res<ExperimentOverrides>,
    mut query: Query<(&mut Transform, &mut Visibility), With<EclipticPlaneMesh>>,
) {
    let Ok((mut tf, mut vis)) = query.get_single_mut() else { return };
    if !visible.0 { *vis = Visibility::Hidden; return; }

    let sun_pos = scale.ecliptic_to_bevy(sim_state.0.sun.position_m);

    if *model_kind == SimModelKind::Realistic {
        // Keplerian ellipse: semi-major a, semi-minor b, centred at the ellipse centre.
        // Col order (peri_dir, min_dir, Vec3::Y) maps local X→peri, Y→minor, Z→up.
        let w        = EARTH_ARG_PERIAPSIS_RAD as f32;
        let a        = (EARTH_SEMI_MAJOR_AXIS_M * scale.display_per_m) as f32;
        let e        = overrides.eccentricity as f32;
        let b        = a * (1.0 - e * e).sqrt();
        let peri_dir = Vec3::new( w.cos(), 0.0, -w.sin());
        let min_dir  = Vec3::new(-w.sin(), 0.0, -w.cos());
        *tf = Transform {
            translation: sun_pos - peri_dir * (a * e),
            rotation: Quat::from_mat3(&Mat3::from_cols(peri_dir, min_dir, Vec3::Y)),
            scale: Vec3::new(a, b, 1.0),
        };
    } else {
        // Circle centred at Sun in the ecliptic (Bevy XZ) plane.
        // Local X → Bevy +X, local Y → Bevy -Z (ecliptic +Y), local Z → Bevy +Y.
        let r = (EARTH_SEMI_MAJOR_AXIS_M * scale.display_per_m) as f32;
        *tf = Transform {
            translation: sun_pos,
            rotation: Quat::from_mat3(&Mat3::from_cols(Vec3::X, Vec3::NEG_Z, Vec3::Y)),
            scale: Vec3::new(r, r, 1.0),
        };
    }
    *vis = Visibility::Visible;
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

/// Cross markers at the ascending and descending lunar nodes.
/// Orange (+) = ascending node (Moon crosses ecliptic going north),
/// purple (+) = descending.  The orbital plane fill is handled by
/// `update_lunar_node_plane_mesh`.
pub fn draw_lunar_nodes(
    mut gizmos: Gizmos,
    visible: Res<LunarNodesVisible>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    model_kind: Res<SimModelKind>,
    overrides: Res<ExperimentOverrides>,
) {
    if !visible.0 { return; }
    let state     = &sim_state.0;
    let earth_pos = scale.ecliptic_to_bevy(state.earth.position_m);
    let a         = (MOON_SEMI_MAJOR_AXIS_M * scale.display_per_m * scale.moon_distance_factor) as f32;
    let omega     = state.moon_omega_rad as f32;
    let node_dir  = Vec3::new(omega.cos(), 0.0, -omega.sin());
    let moon_normal = moon_orbit_normal_bevy(overrides.moon_inclination_rad() as f32, omega);

    // Node distances — orbit equation r = a(1-e²)/(1+e·cos f).
    // Ascending node: f = -ω → cos f = cos ω;  Descending: f = π-ω → cos f = -cos ω.
    let (r_asc, r_desc) = if *model_kind == SimModelKind::Realistic {
        let w            = state.moon_arg_periapsis_rad as f32;
        let e            = MOON_ECCENTRICITY as f32;
        let one_minus_e2 = 1.0 - e * e;
        (a * one_minus_e2 / (1.0 + e * w.cos()),
         a * one_minus_e2 / (1.0 - e * w.cos()))
    } else {
        (a, a)
    };

    let tang   = moon_normal.cross(node_dir).normalize();
    let arm    = a * 0.09;
    let asc_c  = Color::srgba(0.90, 0.58, 0.22, 0.92);
    let desc_c = Color::srgba(0.62, 0.45, 0.92, 0.92);

    let asc_pos  = earth_pos + node_dir * r_asc;
    gizmos.line(asc_pos - tang        * arm, asc_pos + tang        * arm, asc_c);
    gizmos.line(asc_pos - moon_normal * arm, asc_pos + moon_normal * arm, asc_c);

    let desc_pos = earth_pos - node_dir * r_desc;
    gizmos.line(desc_pos - tang        * arm, desc_pos + tang        * arm, desc_c);
    gizmos.line(desc_pos - moon_normal * arm, desc_pos + moon_normal * arm, desc_c);
}

/// Reposition the lunar orbital plane transparent disc mesh each frame.
pub fn update_lunar_node_plane_mesh(
    visible: Res<LunarNodesVisible>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    model_kind: Res<SimModelKind>,
    overrides: Res<ExperimentOverrides>,
    mut query: Query<(&mut Transform, &mut Visibility), With<LunarNodePlaneMesh>>,
) {
    let Ok((mut tf, mut vis)) = query.get_single_mut() else { return };
    if !visible.0 { *vis = Visibility::Hidden; return; }

    let earth_pos = scale.ecliptic_to_bevy(sim_state.0.earth.position_m);
    let a = (MOON_SEMI_MAJOR_AXIS_M * scale.display_per_m * scale.moon_distance_factor) as f32;

    if *model_kind == SimModelKind::Realistic {
        let big_w = sim_state.0.moon_omega_rad as f32;
        let incl  = overrides.moon_inclination_rad() as f32;
        let w     = sim_state.0.moon_arg_periapsis_rad as f32;
        let e     = MOON_ECCENTRICITY as f32;
        let b     = a * (1.0 - e * e).sqrt();

        let (cos_w, sin_w)   = (w.cos(), w.sin());
        let (cos_bw, sin_bw) = (big_w.cos(), big_w.sin());
        let (cos_i, sin_i)   = (incl.cos(), incl.sin());

        let px_e     = cos_w * cos_bw - sin_w * cos_i * sin_bw;
        let py_e     = cos_w * sin_bw + sin_w * cos_i * cos_bw;
        let pz_e     = sin_w * sin_i;
        let peri_dir = Vec3::new(px_e, pz_e, -py_e).normalize();

        let mx_e    = -sin_w * cos_bw - cos_w * cos_i * sin_bw;
        let my_e    = -sin_w * sin_bw + cos_w * cos_i * cos_bw;
        let mz_e    =  cos_w * sin_i;
        let min_dir = Vec3::new(mx_e, mz_e, -my_e).normalize();

        let normal = peri_dir.cross(min_dir);
        *tf = Transform {
            translation: earth_pos - peri_dir * (a * e),
            rotation: Quat::from_mat3(&Mat3::from_cols(peri_dir, min_dir, normal)),
            scale: Vec3::new(a, b, 1.0),
        };
    } else {
        let moon_normal = moon_orbit_normal_bevy(overrides.moon_inclination_rad() as f32, sim_state.0.moon_omega_rad as f32);
        let aux   = if moon_normal.dot(Vec3::X).abs() < 0.9 { Vec3::X } else { Vec3::Z };
        let u_dir = moon_normal.cross(aux).normalize();
        let v_dir = moon_normal.cross(u_dir).normalize();
        *tf = Transform {
            translation: earth_pos,
            rotation: Quat::from_mat3(&Mat3::from_cols(u_dir, v_dir, moon_normal)),
            scale: Vec3::new(a, a, 1.0),
        };
    }
    *vis = Visibility::Visible;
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
    let arc_r = frame.earth_r * 2.2; // same radius as body path arc

    // Horizon ring at the tangent plane, cardinal tick marks
    draw_ring(&mut gizmos, frame.position, frame.zenith, arc_r, 72, Color::srgba(0.30, 0.85, 0.55, 0.35));
    let tick = arc_r * 0.08;
    for (dir, color) in [
        ( frame.north, Color::srgb(0.4, 0.65, 1.0)),
        ( frame.east,  Color::srgb(0.85, 0.85, 0.85)),
        (-frame.north, Color::srgb(1.0, 0.4, 0.3)),
        (-frame.east,  Color::srgb(0.85, 0.85, 0.85)),
    ] {
        let tip = frame.position + dir * arc_r;
        gizmos.line(tip, tip + dir * tick, color);
    }

    // Local meridian: arc from south horizon through zenith to north horizon
    let segs = 36_u32;
    for i in 0..segs {
        let t0 = i as f32 / segs as f32 * PI;       // 0 = south, PI/2 = zenith, PI = north
        let t1 = (i + 1) as f32 / segs as f32 * PI;
        // south → zenith → north as pitch goes 0→90→0 from south to north
        let dir0 = (-frame.north * t0.cos() + frame.zenith * t0.sin()).normalize();
        let dir1 = (-frame.north * t1.cos() + frame.zenith * t1.sin()).normalize();
        gizmos.line(
            frame.position + dir0 * arc_r,
            frame.position + dir1 * arc_r,
            Color::srgba(0.55, 0.75, 0.55, 0.25),
        );
    }

    // Zenith marker: small circle at the top of the dome
    draw_ring(&mut gizmos, frame.position + frame.zenith * arc_r, frame.zenith, arc_r * 0.03, 12, Color::srgba(0.55, 0.85, 0.55, 0.55));
}

/// Sun and Moon sky-path arcs: 25 hourly samples spanning the current solar day.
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

    // 25 samples: -12 h … +12 h in 1 h steps
    const N: i32 = 25;
    let mut sun_prev: Option<(Vec3, f64)> = None;
    let mut moon_prev: Option<(Vec3, f64)> = None;

    for i in 0..N {
        let dt = (i - N / 2) as f64 * 3600.0;
        let t = SimTime::from_seconds(t0 + dt);
        let s = active_model.0.evaluate(t);

        let (zen, nor, eas) = observer_local_frame(lat_deg.0, lon_deg.0, s.earth.orientation);
        let zenith_b = Vec3::new(zen.x as f32,  zen.z as f32, -zen.y as f32);
        let north_b  = Vec3::new(nor.x as f32,  nor.z as f32, -nor.y as f32);
        let east_b   = Vec3::new(eas.x as f32,  eas.z as f32, -eas.y as f32);

        let sky_point = |alt_deg: f64, az_deg: f64| -> Vec3 {
            let yaw   = az_deg.to_radians() as f32;
            let pitch = alt_deg.to_radians() as f32;
            frame.position
                + (north_b * pitch.cos() * yaw.cos()
                    + east_b * pitch.cos() * yaw.sin()
                    + zenith_b * pitch.sin())
                .normalize()
                * arc_r
        };

        if sun_path_visible.0 {
            let sun_dir = (s.sun.position_m - s.earth.position_m).normalize();
            let (alt, az) = altitude_azimuth(sun_dir, zen, nor, eas);
            let pt = sky_point(alt, az);
            if let Some((prev_pt, prev_alt)) = sun_prev {
                // Draw line segment above the below-horizon threshold
                if alt > -8.0 || prev_alt > -8.0 {
                    let alpha = if alt > 0.0 && prev_alt > 0.0 { 0.75_f32 } else { 0.25 };
                    gizmos.line(prev_pt, pt, Color::srgba(1.0, 0.75, 0.15, alpha));
                }
            }
            sun_prev = Some((pt, alt));
        }

        if moon_path_visible.0 {
            let moon_dir = (s.moon.position_m - s.earth.position_m).normalize();
            let (alt, az) = altitude_azimuth(moon_dir, zen, nor, eas);
            let pt = sky_point(alt, az);
            if let Some((prev_pt, prev_alt)) = moon_prev {
                if alt > -8.0 || prev_alt > -8.0 {
                    let alpha = if alt > 0.0 && prev_alt > 0.0 { 0.75_f32 } else { 0.25 };
                    gizmos.line(prev_pt, pt, Color::srgba(0.55, 0.68, 0.95, alpha));
                }
            }
            moon_prev = Some((pt, alt));
        }
    }

    // Current-position dot for each visible body
    let s_now = &sim_state.0;
    let (zen, nor, eas) = observer_local_frame(lat_deg.0, lon_deg.0, s_now.earth.orientation);
    let zenith_b = Vec3::new(zen.x as f32, zen.z as f32, -zen.y as f32);
    let north_b  = Vec3::new(nor.x as f32, nor.z as f32, -nor.y as f32);
    let east_b   = Vec3::new(eas.x as f32, eas.z as f32, -eas.y as f32);
    let sky_now = |alt_deg: f64, az_deg: f64| -> Vec3 {
        let yaw = az_deg.to_radians() as f32;
        let pitch = alt_deg.to_radians() as f32;
        frame.position
            + (north_b * pitch.cos() * yaw.cos()
                + east_b * pitch.cos() * yaw.sin()
                + zenith_b * pitch.sin())
            .normalize()
            * arc_r
    };

    if sun_path_visible.0 {
        let sun_dir = (s_now.sun.position_m - s_now.earth.position_m).normalize();
        let (alt, az) = altitude_azimuth(sun_dir, zen, nor, eas);
        let pt = sky_now(alt, az);
        let normal = (pt - frame.position).normalize();
        draw_ring(&mut gizmos, pt, normal, arc_r * 0.045, 12, Color::srgba(1.0, 0.9, 0.3, 0.95));
    }

    if moon_path_visible.0 {
        let moon_dir = (s_now.moon.position_m - s_now.earth.position_m).normalize();
        let (alt, az) = altitude_azimuth(moon_dir, zen, nor, eas);
        let pt = sky_now(alt, az);
        let normal = (pt - frame.position).normalize();
        draw_ring(&mut gizmos, pt, normal, arc_r * 0.04, 12, Color::srgba(0.7, 0.8, 1.0, 0.95));
    }
}

// ── Orbital plane disc meshes ─────────────────────────────────────────────────

/// Marks the transparent ecliptic plane disc mesh entity.
#[derive(Component)]
pub struct EclipticPlaneMesh;

/// Marks the transparent lunar orbital plane disc mesh entity.
#[derive(Component)]
pub struct LunarNodePlaneMesh;

/// Spawn two persistent transparent disc meshes for the ecliptic and lunar orbital planes.
/// Each mesh is a unit `Circle` (local XY plane, normal = +Z); the update systems set its
/// transform every frame so scale and rotation encode the correct ellipse or circle.
pub fn spawn_plane_meshes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Resolution must match the orbit ring segment counts so the disc edge
    // aligns exactly with the orbit gizmo at every zoom level.
    let earth_disc = meshes.add(Circle::new(1.0).mesh().resolution(2880));
    let moon_disc  = meshes.add(Circle::new(1.0).mesh().resolution(360));

    commands.spawn((
        Mesh3d(earth_disc),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.45, 0.52, 0.90, 0.07),
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            double_sided: true,
            unlit: true,
            ..default()
        })),
        Transform::default(),
        Visibility::Hidden,
        EclipticPlaneMesh,
    ));

    commands.spawn((
        Mesh3d(moon_disc),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.92, 0.72, 0.22, 0.07),
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            double_sided: true,
            unlit: true,
            ..default()
        })),
        Transform::default(),
        Visibility::Hidden,
        LunarNodePlaneMesh,
    ));
}

// ── Eclipse shadow cones ──────────────────────────────────────────────────────

/// Marks the two smooth umbra-cone mesh entities (one for Moon, one for Earth).
#[derive(Component)]
pub struct UmbraConeMesh {
    pub is_moon: bool,
}

/// Spawn two persistent `Cone` mesh entities for the umbra shadows.
/// Each cone gets its own material so alpha can be updated independently.
pub fn spawn_umbra_cones(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cone_mesh = meshes.add(Cone { radius: 1.0, height: 1.0 });
    for is_moon in [true, false] {
        let mat = materials.add(StandardMaterial {
            base_color: Color::srgba(0.32, 0.32, 0.38, 0.07),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            unlit: true,
            ..default()
        });
        commands.spawn((
            Mesh3d(cone_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::default(),
            Visibility::Hidden,
            UmbraConeMesh { is_moon },
        ));
    }
}

/// Reposition the smooth umbra-cone mesh entities each frame.
/// Geometry is derived directly from the eclipse shadow-cone calculation, so the
/// visual always matches the info panel classification without any binary stub logic.
/// Cones are always shown (schematic at dim alpha); brighten when an eclipse is active.
pub fn update_umbra_cone_transforms(
    visible: Res<EclipseShadowsVisible>,
    eclipse: Res<CurrentEclipseData>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut cones: Query<(&UmbraConeMesh, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>)>,
) {
    if !visible.0 {
        for (_, _, mut vis, _) in cones.iter_mut() { *vis = Visibility::Hidden; }
        return;
    }
    let s    = &sim_state.0;
    let data = &eclipse.0;

    let earth_b     = scale.ecliptic_to_bevy(s.earth.position_m);
    let moon_offset = s.moon.position_m - s.earth.position_m;
    let moon_b      = earth_b + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);

    // Ecliptic unit-vector → Bevy: (x,y,z)_ecl → (x,z,-y)_bevy
    let to_bevy_dir = |v: DVec3| -> Vec3 {
        Vec3::new(v.x as f32, v.z as f32, -v.y as f32).normalize_or_zero()
    };

    let moon_shadow_dir  = to_bevy_dir(data.moon_shadow.axis);
    let earth_shadow_dir = to_bevy_dir(data.earth_shadow.axis);

    // Scale tip distances by moon_distance_factor so the cone geometry is consistent
    // with the 40× rendered Moon-Earth distance.  At mean Moon distance the tip lands
    // just short of Earth (Annular); at perigee it reaches past Earth (Total). ✓
    let dp = scale.display_per_m as f32;
    let mf = scale.moon_distance_factor as f32;
    let moon_tip_d  = data.moon_shadow.umbra_tip_dist  as f32 * dp * mf;
    let earth_tip_d = data.earth_shadow.umbra_tip_dist as f32 * dp * mf;

    for (cone, mut transform, mut vis, mat_handle) in cones.iter_mut() {
        let is_eclipse = if cone.is_moon { data.kind.is_solar() } else { data.kind.is_lunar() };

        // Bright when an eclipse is active; dim schematic appearance otherwise.
        if let Some(mat) = mats.get_mut(&mat_handle.0) {
            let alpha = if is_eclipse { 0.65_f32 } else { 0.18 };
            mat.base_color = Color::srgba(0.32, 0.32, 0.38, alpha);
        }

        let (base_pos, shadow_dir, tip_d, base_r) = if cone.is_moon {
            (moon_b, moon_shadow_dir, moon_tip_d, scale.moon_radius)
        } else {
            (earth_b, earth_shadow_dir, earth_tip_d, scale.earth_radius)
        };

        if shadow_dir.length_squared() < 0.5 || tip_d < 1e-6 {
            *vis = Visibility::Hidden;
            continue;
        }

        let tip_pos = base_pos + shadow_dir * tip_d;
        let diff    = tip_pos - base_pos;
        let length  = diff.length();
        if length < 1e-6 { *vis = Visibility::Hidden; continue; }

        // Cone mesh (MidPoint anchor): tip at local +Y/2, base at local −Y/2.
        // Map +Y → (base→tip direction).
        let dir      = diff / length;
        let rotation = Quat::from_rotation_arc(Vec3::Y, dir);
        *transform = Transform {
            translation: (base_pos + tip_pos) * 0.5,
            rotation,
            scale: Vec3::new(base_r, length, base_r),
        };
        *vis = Visibility::Visible;
    }
}

/// Draw penumbra-only line cones; umbra is rendered as smooth mesh by `update_umbra_cone_transforms`.
pub fn draw_eclipse_shadows(
    mut gizmos: Gizmos,
    visible: Res<EclipseShadowsVisible>,
    eclipse: Res<CurrentEclipseData>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
) {
    if !visible.0 { return; }
    let data = &eclipse.0;
    let s    = &sim_state.0;

    let sun_b       = scale.ecliptic_to_bevy(s.sun.position_m);
    let earth_b     = scale.ecliptic_to_bevy(s.earth.position_m);
    let moon_offset = s.moon.position_m - s.earth.position_m;
    let moon_b      = earth_b + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);

    let draw_penumbra = |gizmos: &mut Gizmos,
                          origin: Vec3, tip: Vec3,
                          r_origin: f32, r_tip: f32,
                          segs: u32, color: Color| {
        let axis = if (tip - origin).length_squared() > 1e-10 {
            (tip - origin).normalize()
        } else { return; };
        let aux = if axis.dot(Vec3::X).abs() < 0.9 { Vec3::X } else { Vec3::Z };
        let u = axis.cross(aux).normalize();
        let v = axis.cross(u);
        for i in 0..segs {
            let t0 = i as f32 / segs as f32 * TAU;
            let t1 = (i + 1) as f32 / segs as f32 * TAU;
            let po0 = origin + (u * t0.cos() + v * t0.sin()) * r_origin;
            let po1 = origin + (u * t1.cos() + v * t1.sin()) * r_origin;
            let pt0 = tip    + (u * t0.cos() + v * t0.sin()) * r_tip;
            let pt1 = tip    + (u * t1.cos() + v * t1.sin()) * r_tip;
            gizmos.line(po0, po1, color);
            gizmos.line(pt0, pt1, color);
            if i % (segs / 4) == 0 { gizmos.line(po0, pt0, color); }
        }
    };

    let moon_r  = scale.moon_radius;
    let earth_r = scale.earth_radius;
    let moon_to_earth_dist = (earth_b - moon_b).length();
    let earth_to_moon_dist = (moon_b  - earth_b).length();
    // Correct shadow directions: from Sun through the caster body, pointing away from Sun.
    let moon_shadow_dir  = (moon_b  - sun_b).normalize();
    let earth_shadow_dir = (earth_b - sun_b).normalize();
    let moon_shadow_tip  = moon_b  + moon_shadow_dir  * moon_to_earth_dist  * 1.1;
    let earth_shadow_tip = earth_b + earth_shadow_dir * earth_to_moon_dist * 1.3;

    // Solar eclipse: penumbra (yellow/gold, widens away from Moon)
    let sa = if data.kind.is_solar() { 0.50_f32 } else { 0.12 };
    draw_penumbra(&mut gizmos, moon_b, moon_shadow_tip, moon_r, moon_r * 2.2, 16, Color::srgba(0.9, 0.75, 0.15, sa));

    // Lunar eclipse: penumbra (blue, widens away from Earth)
    let la = if data.kind.is_lunar() { 0.50_f32 } else { 0.12 };
    draw_penumbra(&mut gizmos, earth_b, earth_shadow_tip, earth_r, earth_r * 1.8, 16, Color::srgba(0.25, 0.45, 0.95, la));
}

// ── Month orbit labels ────────────────────────────────────────────────────────

/// Seconds since J2000 for the 15th of each month in year 2000 (non-leap year mid-month).
const MONTH_MID_SECONDS: [(u8, f64); 12] = [
    (1,  14.0 * 86400.0),   // Jan 15
    (2,  45.0 * 86400.0),   // Feb 15
    (3,  74.0 * 86400.0),   // Mar 15
    (4, 105.0 * 86400.0),   // Apr 15
    (5, 135.0 * 86400.0),   // May 15
    (6, 166.0 * 86400.0),   // Jun 15
    (7, 196.0 * 86400.0),   // Jul 15
    (8, 227.0 * 86400.0),   // Aug 15
    (9, 258.0 * 86400.0),   // Sep 15
    (10, 288.0 * 86400.0),  // Oct 15
    (11, 319.0 * 86400.0),  // Nov 15
    (12, 349.0 * 86400.0),  // Dec 15
];

const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun",
    "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub fn spawn_month_labels(mut commands: Commands) {
    for (i, name) in MONTH_NAMES.iter().enumerate() {
        commands.spawn((
            Text::new(*name),
            TextFont { font_size: 11.0, ..default() },
            TextColor(Color::srgba(0.75, 0.85, 0.65, 0.85)),
            Node { position_type: PositionType::Absolute, ..default() },
            ZIndex(180),
            Visibility::Hidden,
            MonthLabel((i + 1) as u8),
        ));
    }
}

pub fn update_month_labels(
    visible: Res<MonthLabelsVisible>,
    scale: Res<ScaleConfig>,
    camera_q: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut labels: Query<(&MonthLabel, &mut Node, &mut Visibility)>,
) {
    if !visible.0 {
        for (_, _, mut v) in labels.iter_mut() { *v = Visibility::Hidden; }
        return;
    }
    let Ok((camera, cam_gt)) = camera_q.get_single() else { return };
    let Ok(window) = windows.get_single() else { return };
    let win_size = Vec2::new(window.width(), window.height());

    let omega = std::f64::consts::TAU / EARTH_SIDEREAL_YEAR_S;
    // Place labels 1.12× orbit radius out so they clear the orbit ring
    let label_r_factor = 1.12_f64;

    for (month_label, mut node, mut vis) in labels.iter_mut() {
        let idx = (month_label.0 - 1) as usize;
        let (_, t_secs) = MONTH_MID_SECONDS[idx];
        let theta = EARTH_MEAN_LONGITUDE_J2000_RAD + omega * t_secs;
        let ecl_pos = DVec3::new(
            theta.cos() * EARTH_SEMI_MAJOR_AXIS_M * label_r_factor,
            theta.sin() * EARTH_SEMI_MAJOR_AXIS_M * label_r_factor,
            0.0,
        );
        let world_pos = scale.ecliptic_to_bevy(ecl_pos);
        match camera.world_to_viewport(cam_gt, world_pos) {
            Ok(vp) if vp.x > 10.0 && vp.y > 10.0
                   && vp.x < win_size.x - 10.0
                   && vp.y < win_size.y - 10.0 => {
                node.left = Val::Px(vp.x - 10.0);
                node.top  = Val::Px(vp.y - 6.0);
                *vis = Visibility::Inherited;
            }
            _ => { *vis = Visibility::Hidden; }
        }
    }
}

fn draw_lat_circle(gizmos: &mut Gizmos, center: Vec3, north: Vec3, body_r: f32, lat_rad: f32, color: Color) {
    let circle_center = center + north * (body_r * lat_rad.sin());
    let circle_r = (body_r * lat_rad.cos()).abs();
    if circle_r < 1e-6 { return; }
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

/// Elliptical orbit trail: `focus` is the primary body (Sun or Earth), `peri_dir` / `minor_dir`
/// are the unit axes of the ellipse in world space, `a` is the semi-major axis in display units.
fn draw_ellipse_orbit<T: GizmoConfigGroup>(
    gizmos: &mut Gizmos<T>,
    focus: Vec3,
    peri_dir: Vec3,
    minor_dir: Vec3,
    a: f32,
    e: f32,
    segs: u32,
    color: Color,
) {
    // Compute in f64 to avoid cancellation errors near the focus (Earth/Sun position).
    let focus64 = focus.as_dvec3();
    let peri64  = peri_dir.as_dvec3();
    let minor64 = minor_dir.as_dvec3();
    let a64     = a as f64;
    let e64     = e as f64;
    let b64     = a64 * (1.0 - e64 * e64).sqrt();
    let center  = focus64 - peri64 * (a64 * e64);
    let step    = std::f64::consts::TAU / segs as f64;
    for i in 0..segs {
        let t0 = i as f64 * step;
        let t1 = t0 + step;
        let p0 = center + peri64 * (a64 * t0.cos()) + minor64 * (b64 * t0.sin());
        let p1 = center + peri64 * (a64 * t1.cos()) + minor64 * (b64 * t1.sin());
        gizmos.line(p0.as_vec3(), p1.as_vec3(), color);
    }
}

/// Direction-of-motion arrowhead placed on an ellipse at parametric angle `t`.
fn draw_ellipse_arrow(
    gizmos: &mut Gizmos,
    focus: Vec3,
    peri_dir: Vec3,
    minor_dir: Vec3,
    a: f32,
    e: f32,
    t: f32,
    color: Color,
) {
    let b      = a * (1.0 - e * e).sqrt();
    let center = focus - peri_dir * (a * e);
    let tip    = center + peri_dir * (a * t.cos()) + minor_dir * (b * t.sin());
    let tang   = (-peri_dir * (a * t.sin()) + minor_dir * (b * t.cos())).normalize();
    let radial = (tip - center).normalize();
    let wing   = a * 0.09;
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

// ── Surface-view gizmos (render layer 1 only) ────────────────────────────────

/// Gizmo group exclusively for the surface observer window (render layer 1).
/// All other gizmos use the default layer (0), which the surface camera never sees.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct SurfaceViewGizmos;

/// Set the surface-view gizmo group to render on layer 1 only.
pub fn configure_surface_view_gizmos(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<SurfaceViewGizmos>();
    config.render_layers = RenderLayers::layer(1);
}

/// Draw the Moon orbit ring in the surface observer window.
/// Only the Moon orbit is shown — all other overlays are suppressed by render layers.
pub fn draw_moon_orbit_surface(
    mut gizmos: Gizmos<SurfaceViewGizmos>,
    surface_active: Res<SurfaceWindowActive>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    model_kind: Res<SimModelKind>,
    overrides: Res<ExperimentOverrides>,
) {
    if !surface_active.0 { return; }

    let state = &sim_state.0;
    let earth_pos = scale.ecliptic_to_bevy(state.earth.position_m);
    let realistic = *model_kind == SimModelKind::Realistic;

    if realistic {
        let big_w = state.moon_omega_rad as f32;
        let incl  = overrides.moon_inclination_rad() as f32;
        let w     = state.moon_arg_periapsis_rad as f32;
        let a     = (MOON_SEMI_MAJOR_AXIS_M * scale.display_per_m * scale.moon_distance_factor) as f32;
        let e     = MOON_ECCENTRICITY as f32;

        let (cos_w, sin_w)   = (w.cos(), w.sin());
        let (cos_bw, sin_bw) = (big_w.cos(), big_w.sin());
        let (cos_i, sin_i)   = (incl.cos(), incl.sin());

        let px_e = cos_w * cos_bw - sin_w * cos_i * sin_bw;
        let py_e = cos_w * sin_bw + sin_w * cos_i * cos_bw;
        let pz_e = sin_w * sin_i;
        let peri_dir  = Vec3::new(px_e, pz_e, -py_e).normalize();
        let mx_e = -sin_w * cos_bw - cos_w * cos_i * sin_bw;
        let my_e = -sin_w * sin_bw + cos_w * cos_i * cos_bw;
        let mz_e =  cos_w * sin_i;
        let minor_dir = Vec3::new(mx_e, mz_e, -my_e).normalize();

        draw_ellipse_orbit(&mut gizmos, earth_pos, peri_dir, minor_dir, a, e, 360,
            Color::srgba(0.50, 0.50, 0.85, 0.45));
    } else {
        let moon_r      = (state.moon.position_m - state.earth.position_m).length();
        let moon_r_disp = (moon_r * scale.display_per_m * scale.moon_distance_factor) as f32;
        let moon_normal = moon_orbit_normal_bevy(overrides.moon_inclination_rad() as f32, state.moon_omega_rad as f32);
        draw_ring(&mut gizmos, earth_pos, moon_normal, moon_r_disp, 360,
            Color::srgba(0.50, 0.50, 0.85, 0.45));
    }
}
