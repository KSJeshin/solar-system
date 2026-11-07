use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};
use bevy::ecs::system::SystemParam;
use bevy::gizmos::config::{GizmoConfigGroup, GizmoConfigStore};
use bevy::prelude::*;
use bevy::render::view::RenderLayers;
use bevy::window::PrimaryWindow;
use crate::astronomy::coordinates::{altitude_azimuth, observer_local_frame};
use crate::astronomy::model::body_state::BodyId;
use crate::camera::controller::{CameraFollowTarget, MainCamera, SurfaceWindowActive};
use crate::astronomy::time::constants::{
    EARTH_MEAN_LONGITUDE_J2000_RAD, EARTH_SEMI_MAJOR_AXIS_M, EARTH_SIDEREAL_YEAR_S,
    EARTH_ARG_PERIAPSIS_RAD,
};
use crate::astronomy::time::SimTime;
use bevy::math::DVec3;
use crate::simulation::SimModelKind;
use crate::simulation::state::{ActiveModel, CurrentSimState};
use super::bodies::{BodyMarker, EmbLabel, LabelsVisible};
use super::moon_phase::MoonPhaseVisible;
use super::scale::ScaleConfig;
use super::orientation::{
    BodyLinesVisible, DateLineVisible,
    EarthEqPlaneVisible, EclipticPlaneVisible,
    EclipseShadowsVisible, EquatorVisible, GeoGridVisible, HorizonVisible, InertialRefVisible,
    LunarNodesVisible, MonthLabel, MonthLabelsVisible, MoonPathVisible, OrbitsVisible,
    RotationAxesVisible, SunPathVisible, SunRaysVisible, ObserverVisible, ObserverLatDeg,
    ObserverLonDeg, TerminatorVisible, TropicsLatLinesVisible, UtcMeridianVisible,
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
    let moon_pos    = earth_pos + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);
    // EMB display position: amplify the EMB-Earth offset with moon_distance_factor so
    // the EMB sits correctly between Earth and Moon in the exaggerated display space.
    // Earth, EMB, Moon are always strictly collinear; the two lines below share that line.
    let emb_offset  = state.emb_position_m - state.earth.position_m;
    let emb_pos     = earth_pos + scale.ecliptic_offset_to_bevy(emb_offset, scale.moon_distance_factor);

    // ── Body lines ────────────────────────────────────────────────────────────
    // All lines radiate from the EMB — the physical centre of the Earth-Moon system.
    // EMB→Moon and EMB→Earth are always collinear (Earth-EMB-Moon are colinear by definition).
    if show_lines {
        gizmos.line(emb_pos, sun_pos,
            Color::srgba(1.00, 0.88, 0.35, 0.22)); // EMB-Sun
        gizmos.line(emb_pos, moon_pos,
            Color::srgba(0.62, 0.62, 0.80, 0.28)); // EMB-Moon
        gizmos.line(emb_pos, earth_pos,
            Color::srgba(0.30, 0.72, 0.50, 0.35)); // EMB-Earth (shows Earth's wobble offset)
    }

    if !show_orbits { return; }

    let realistic = *model_kind == SimModelKind::Realistic;

    // ── Earth orbit ───────────────────────────────────────────────────────────
    // Flatten emb_pos and earth_pos to Y=0 before computing the orbit focus.
    // emb_pos.y ≈ 0.001 Bevy because ecliptic_offset_to_bevy applies moon_distance_factor
    // to ecliptic Z → Bevy Y (Moon 5.145° inclination × factor=40). Using emb_pos directly
    // lifts the ring above the ecliptic (the vertical gap). Flattening keeps the ring in
    // the ecliptic plane while preserving the in-ecliptic Earth-EMB offset so the edge
    // passes through emb_flat (not through Earth), valid for any followed body.
    let w            = EARTH_ARG_PERIAPSIS_RAD as f32;
    let e            = overrides.eccentricity as f32;
    let peri_dir     = Vec3::new( w.cos(), 0.0, -w.sin());
    let minor_dir    = Vec3::new(-w.sin(), 0.0, -w.cos());
    let emb_flat     = Vec3::new(emb_pos.x, 0.0, emb_pos.z);
    let earth_flat   = Vec3::new(earth_pos.x, 0.0, earth_pos.z);
    let orbit_focus  = emb_flat + (sun_pos - earth_flat);
    let emb_r        = (earth_flat - sun_pos).length();
    // Polar form: r = a(1−e²)/(1+e·cosθ) → a = r·(1+e·cosθ)/(1−e²)
    let cos_theta    = (earth_flat - sun_pos).normalize_or_zero().dot(peri_dir);
    let a            = emb_r * (1.0 + e * cos_theta) / (1.0 - e * e).max(1e-6);
    if realistic {
        draw_ellipse_orbit(&mut gizmos, orbit_focus, peri_dir, minor_dir, a, e, segs.orbit_major,
            Color::srgba(0.30, 0.48, 0.82, 0.30));
        draw_ellipse_arrow(&mut gizmos, orbit_focus, peri_dir, minor_dir, a, e, PI * 0.75,
            Color::srgba(0.40, 0.58, 0.92, 0.70));
    } else {
        draw_ring(&mut gizmos, orbit_focus, Vec3::Y, emb_r, segs.orbit_major,
            Color::srgba(0.30, 0.48, 0.82, 0.30));
        draw_orbit_arrow(&mut gizmos, orbit_focus, Vec3::Y, emb_r,
            PI * 0.75, Color::srgba(0.40, 0.58, 0.92, 0.70));
    }

    // ── Moon orbit ────────────────────────────────────────────────────────────
    let moon_vec    = moon_pos - emb_pos;
    let moon_dir    = moon_vec.normalize_or_zero();
    let moon_r_disp = moon_vec.length();
    let kep_normal  = moon_orbit_normal_bevy(overrides.moon_inclination_rad() as f32, state.moon_omega_rad as f32);
    // Gram-Schmidt: tilt the ring normal so the ring plane exactly contains moon_pos,
    // correcting for Meeus latitude perturbations (~1880 km off the Keplerian plane).
    let ring_normal = (kep_normal - moon_dir * moon_dir.dot(kep_normal)).normalize_or_zero();
    draw_ring(&mut gizmos, emb_pos, ring_normal, moon_r_disp, segs.orbit_minor,
        Color::srgba(0.50, 0.50, 0.68, 0.25));
    draw_orbit_arrow(&mut gizmos, emb_pos, ring_normal, moon_r_disp,
        PI * 0.75, Color::srgba(0.60, 0.60, 0.78, 0.65));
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

        // Reference meridian arc: body-fixed half arc that rotates with the body.
        // Earth is skipped — its prime meridian and date line are shown by dedicated
        // toggles (UTC Mer. / Date Line) in the Geo section.
        // For Moon: tidally-locked sub-Earth direction (body +X always faces Earth).
        // For Sun: sub-Earth direction rotating with the Carrington period.
        if marker.0 == BodyId::Earth { continue; }

        let ref_pos = match marker.0 {
            BodyId::Sun => earth_pos,
            _           => sun_pos,
        };
        let ref_dir = (ref_pos - pos).normalize();
        let sun_eq  = {
            let raw = ref_dir - north * ref_dir.dot(north);
            if raw.length() > 0.01 { raw.normalize() } else { transform.rotation * Vec3::X }
        };
        let eq_dir = match marker.0 {
            BodyId::Moon => transform.rotation * Vec3::X,
            _ => {
                let solar_day_s: f64 = match marker.0 {
                    BodyId::Sun  => 25.38 * 86_400.0,
                    _            => unreachable!(),
                };
                let f = (t_s / solar_day_s).fract() as f32;
                Quat::from_axis_angle(north, TAU * (f - 0.5)) * sun_eq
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

/// Prime meridian (0° longitude) and International Date Line (180°) as highlighted half-arcs.
pub fn draw_utc_dateline(
    mut gizmos: Gizmos,
    utc_vis: Res<UtcMeridianVisible>,
    dateline_vis: Res<DateLineVisible>,
    bodies: Query<(&BodyMarker, &Transform)>,
) {
    if !utc_vis.0 && !dateline_vis.0 { return; }
    let Some((_, earth)) = bodies.iter().find(|(m, _)| m.0 == BodyId::Earth) else { return; };
    let pos   = earth.translation;
    let north = earth.rotation * Vec3::Z;
    let r     = earth.scale.x * 1.004;
    let prime = earth.rotation * Vec3::X; // 0° longitude: +X = Prime Meridian
    if utc_vis.0 {
        draw_half_meridian(&mut gizmos, pos, north, prime, r, 36,
            Color::srgba(0.78, 0.78, 0.72, 0.72));
    }
    if dateline_vis.0 {
        draw_half_meridian(&mut gizmos, pos, north, -prime, r, 36,
            Color::srgba(0.25, 0.62, 0.32, 0.60));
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

    let sun_pos    = scale.ecliptic_to_bevy(sim_state.0.sun.position_m);
    let earth_pos  = scale.ecliptic_to_bevy(sim_state.0.earth.position_m);
    let emb_offset = sim_state.0.emb_position_m - sim_state.0.earth.position_m;
    let emb_pos    = earth_pos + scale.ecliptic_offset_to_bevy(emb_offset, scale.moon_distance_factor);

    // Flatten to Y=0 (matches draw_orbit_trails): eliminates the vertical lift from
    // Moon inclination exaggeration while keeping the in-ecliptic Earth-EMB offset.
    let w            = EARTH_ARG_PERIAPSIS_RAD as f32;
    let e            = overrides.eccentricity as f32;
    let peri_dir     = Vec3::new( w.cos(), 0.0, -w.sin());
    let min_dir      = Vec3::new(-w.sin(), 0.0, -w.cos());
    let emb_flat     = Vec3::new(emb_pos.x, 0.0, emb_pos.z);
    let earth_flat   = Vec3::new(earth_pos.x, 0.0, earth_pos.z);
    let orbit_focus  = emb_flat + (sun_pos - earth_flat);
    let emb_r        = (earth_flat - sun_pos).length();
    let cos_theta    = (earth_flat - sun_pos).normalize_or_zero().dot(peri_dir);
    let a            = emb_r * (1.0 + e * cos_theta) / (1.0 - e * e).max(1e-6);

    if *model_kind == SimModelKind::Realistic {
        // Keplerian ellipse: semi-major a, semi-minor b, centred at the ellipse centre.
        let b = a * (1.0 - e * e).sqrt();
        *tf = Transform {
            translation: orbit_focus - peri_dir * (a * e),
            rotation: Quat::from_mat3(&Mat3::from_cols(peri_dir, min_dir, Vec3::Y)),
            scale: Vec3::new(a, b, 1.0),
        };
    } else {
        // Circle centred at orbit_focus; edge passes through emb_flat (ecliptic projection of EMB).
        *tf = Transform {
            translation: orbit_focus,
            rotation: Quat::from_mat3(&Mat3::from_cols(Vec3::X, Vec3::NEG_Z, Vec3::Y)),
            scale: Vec3::new(emb_r, emb_r, 1.0),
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
    overrides: Res<ExperimentOverrides>,
) {
    if !visible.0 { return; }
    let state       = &sim_state.0;
    let earth_pos   = scale.ecliptic_to_bevy(state.earth.position_m);
    let moon_offset = state.moon.position_m - state.earth.position_m;
    let moon_pos    = earth_pos + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);
    let emb_offset  = state.emb_position_m - state.earth.position_m;
    let emb_pos     = earth_pos + scale.ecliptic_offset_to_bevy(emb_offset, scale.moon_distance_factor);

    let moon_vec    = moon_pos - emb_pos;
    let moon_dir    = moon_vec.normalize_or_zero();
    let moon_r_disp = moon_vec.length();

    // Gram-Schmidt ring normal — identical to draw_orbit_trails so nodes align with the ring.
    let omega       = state.moon_omega_rad as f32;
    let kep_normal  = moon_orbit_normal_bevy(overrides.moon_inclination_rad() as f32, omega);
    let ring_normal = (kep_normal - moon_dir * moon_dir.dot(kep_normal)).normalize_or_zero();

    // Project node direction onto the ring plane so nodes sit exactly on the ring edge.
    let node_dir_raw = Vec3::new(omega.cos(), 0.0, -omega.sin());
    let node_dir = (node_dir_raw - ring_normal * node_dir_raw.dot(ring_normal)).normalize_or_zero();

    let tang   = ring_normal.cross(node_dir).normalize();
    let arm    = moon_r_disp * 0.09;
    let asc_c  = Color::srgba(0.90, 0.58, 0.22, 0.92);
    let desc_c = Color::srgba(0.62, 0.45, 0.92, 0.92);

    let asc_pos  = emb_pos + node_dir * moon_r_disp;
    gizmos.line(asc_pos - tang        * arm, asc_pos + tang        * arm, asc_c);
    gizmos.line(asc_pos - ring_normal * arm, asc_pos + ring_normal * arm, asc_c);

    let desc_pos = emb_pos - node_dir * moon_r_disp;
    gizmos.line(desc_pos - tang        * arm, desc_pos + tang        * arm, desc_c);
    gizmos.line(desc_pos - ring_normal * arm, desc_pos + ring_normal * arm, desc_c);
}

/// Reposition the lunar orbital plane transparent disc mesh each frame.
pub fn update_lunar_node_plane_mesh(
    visible: Res<LunarNodesVisible>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    overrides: Res<ExperimentOverrides>,
    mut query: Query<(&mut Transform, &mut Visibility), With<LunarNodePlaneMesh>>,
) {
    let Ok((mut tf, mut vis)) = query.get_single_mut() else { return };
    if !visible.0 { *vis = Visibility::Hidden; return; }

    let earth_pos   = scale.ecliptic_to_bevy(sim_state.0.earth.position_m);
    let moon_offset = sim_state.0.moon.position_m - sim_state.0.earth.position_m;
    let moon_pos    = earth_pos + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);
    let emb_offset  = sim_state.0.emb_position_m - sim_state.0.earth.position_m;
    let emb_pos     = earth_pos + scale.ecliptic_offset_to_bevy(emb_offset, scale.moon_distance_factor);
    // Use actual Moon-EMB display distance so disc edge matches the orbit ring exactly.
    let moon_r_disp = (moon_pos - emb_pos).length();

    // Gram-Schmidt: disc normal adjusted so the disc plane exactly contains moon_pos.
    let moon_dir    = (moon_pos - emb_pos).normalize_or_zero();
    let kep_normal  = moon_orbit_normal_bevy(overrides.moon_inclination_rad() as f32, sim_state.0.moon_omega_rad as f32);
    let moon_normal = (kep_normal - moon_dir * moon_dir.dot(kep_normal)).normalize_or_zero();
    let aux   = if moon_normal.dot(Vec3::X).abs() < 0.9 { Vec3::X } else { Vec3::Z };
    let u_dir = moon_normal.cross(aux).normalize();
    let v_dir = moon_normal.cross(u_dir).normalize();
    *tf = Transform {
        translation: emb_pos,
        rotation: Quat::from_mat3(&Mat3::from_cols(u_dir, v_dir, moon_normal)),
        scale: Vec3::new(moon_r_disp, moon_r_disp, 1.0),
    };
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

/// Cap a rise window that has one or both fallback (non-horizon) endpoints.
/// When both rises were actually found we never trim, preserving the Moon's
/// ~24 h 50 min rise-to-rise cycle.
///
/// Cases:
///   neither found → circumpolar / polar-night: anchor arc at the sample whose
///                   sky direction is most eastward within ±12 h of now, then
///                   draw exactly ONE_DAY steps forward (east-to-east loop).
///   start only    → real rise anchors start; cap end to ONE_DAY+1 steps so the
///                   open tail has one extra segment rather than a hard clip.
///   end only      → real rise anchors end; cap start symmetrically.
fn cap_rise_window(
    start: &mut usize, end: &mut usize,
    has_r1: bool, has_r2: bool,
    now_idx: usize, n: usize,
    pts: &[(Vec3, f64)], east: Vec3, origin: Vec3,
) {
    if has_r1 && has_r2 { return; }
    const ONE_DAY: usize = 48; // 48 × 30 min = 24 h
    let last = n.saturating_sub(2); // max valid end (pts[last+1] = pts[n-1] is still in bounds)

    if !has_r1 && !has_r2 {
        // Fully circumpolar or polar-night: find the easternmost sky sample
        // within ±12 h of now and draw ONE_DAY steps from there.
        let lo = now_idx.saturating_sub(24);
        let hi = (now_idx + 24).min(n - 1);
        let east_proj = |i: usize| -> f32 {
            let dir = (pts[i].0 - origin).normalize();
            dir.dot(east)
        };
        let east_idx = (lo..=hi)
            .max_by(|&a, &b| east_proj(a).partial_cmp(&east_proj(b))
                .unwrap_or(std::cmp::Ordering::Equal))
            .unwrap_or(now_idx);
        // Clamp start so ONE_DAY steps forward stays within [0, last].
        let s = east_idx.min(last.saturating_sub(ONE_DAY));
        *start = s;
        *end   = s + ONE_DAY;
    } else if has_r1 {
        // Real rise at start; extend end by ONE_DAY + 1 (one extra segment).
        if end.saturating_sub(*start) > ONE_DAY {
            *end = (*start + ONE_DAY + 1).min(last);
        }
    } else {
        // Real rise at end; extend start by ONE_DAY + 1 (one extra segment).
        if end.saturating_sub(*start) > ONE_DAY {
            *start = end.saturating_sub(ONE_DAY + 1);
        }
    }
}

/// Return the lower index of the most-recent rise crossing before `now_idx`
/// and of the next rise crossing after that, plus existence flags.
/// A rise at pair (i, i+1) means `alts[i] <= 0.0 && alts[i+1] > 0.0`.
fn find_rise_window(alts: &[f64], now_idx: usize) -> (usize, usize, bool, bool) {
    let n = alts.len();
    let mut rise1: Option<usize> = None;
    for i in (0..now_idx).rev() {
        if alts[i] <= 0.0 && alts[i + 1] > 0.0 {
            rise1 = Some(i);
            break;
        }
    }
    let search_from = rise1.map(|r| r + 2).unwrap_or(1);
    let mut rise2: Option<usize> = None;
    for i in search_from..(n - 1) {
        if alts[i] <= 0.0 && alts[i + 1] > 0.0 {
            rise2 = Some(i);
            break;
        }
    }
    let start = rise1.unwrap_or(0);
    let end   = rise2.unwrap_or(n.saturating_sub(2));
    (start, end, rise1.is_some(), rise2.is_some())
}

/// Interpolate to the exact horizon-ring point where altitude crosses 0°.
fn horizon_cross_pt(pa: Vec3, pb: Vec3, alt_a: f64, alt_b: f64, origin: Vec3, radius: f32) -> Vec3 {
    let frac = (alt_a / (alt_a - alt_b)).clamp(0.0, 1.0) as f32;
    let interp = pa.lerp(pb, frac);
    origin + (interp - origin).normalize() * radius
}

/// Draw one rise-to-rise arc segment using the supplied gizmo group.
/// Segments above horizon use `above` colour; below use `below`.
/// `hz_start`/`hz_end` (when Some) pin the arc endpoints exactly on the horizon ring.
fn draw_rise_arc<T: GizmoConfigGroup>(
    gizmos: &mut Gizmos<T>,
    pts: &[(Vec3, f64)],
    start: usize,
    end: usize,
    hz_start: Option<Vec3>,
    hz_end: Option<Vec3>,
    origin: Vec3,
    radius: f32,
    above: Color,
    below: Color,
) {
    for i in start..=end {
        let (pa, alt_a) = if i == start {
            hz_start.map(|h| (h, 0.0_f64)).unwrap_or((pts[i].0, pts[i].1))
        } else {
            (pts[i].0, pts[i].1)
        };
        let (pb, alt_b) = if i == end {
            hz_end.map(|h| (h, 0.0_f64)).unwrap_or((pts[i + 1].0, pts[i + 1].1))
        } else {
            (pts[i + 1].0, pts[i + 1].1)
        };

        if alt_a >= 0.0 && alt_b >= 0.0 {
            gizmos.line(pa, pb, above);
        } else if alt_a < 0.0 && alt_b < 0.0 {
            gizmos.line(pa, pb, below);
        } else if alt_a >= 0.0 {
            let hz = horizon_cross_pt(pa, pb, alt_a, alt_b, origin, radius);
            gizmos.line(pa, hz, above);
            gizmos.line(hz, pb, below);
        } else {
            let hz = horizon_cross_pt(pa, pb, alt_a, alt_b, origin, radius);
            gizmos.line(pa, hz, below);
            gizmos.line(hz, pb, above);
        }
    }
}

/// Sun and Moon sky-path arcs: one complete rise-to-rise cycle centred on now.
/// Arc curves are only drawn when the horizon overlay is also enabled; the
/// current-position small-ring markers follow the path switch alone.
pub fn draw_body_paths(
    mut gizmos: Gizmos<PathOverlayGizmos>,
    sun_path_visible: Res<SunPathVisible>,
    moon_path_visible: Res<MoonPathVisible>,
    horizon_visible: Res<HorizonVisible>,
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
    let draw_arcs = horizon_visible.0;

    // All arc projections use the CURRENT observer frame (frame.north/east/zenith).
    // Using per-sample time-varying vectors would scatter arc points across the full
    // Bevy sphere as Earth rotates, putting most segments behind the Earth mesh where
    // normal depth testing hides them.  Fixing the projection frame keeps the whole
    // arc on the observer-facing hemisphere and visible from the orbit camera.
    let sky_point = |alt_deg: f64, az_deg: f64| -> Vec3 {
        let yaw   = az_deg.to_radians() as f32;
        let pitch = alt_deg.to_radians() as f32;
        frame.position
            + (frame.north * pitch.cos() * yaw.cos()
                + frame.east  * pitch.cos() * yaw.sin()
                + frame.zenith * pitch.sin())
            .normalize()
            * arc_r
    };

    // 97 samples: -24 h … +24 h in 30-minute steps.
    const N: usize = 97;
    const NOW: usize = N / 2; // index 48 = t = 0
    const STEP_S: f64 = 1800.0;

    let mut sun_pts:  Vec<(Vec3, f64)> = Vec::with_capacity(N);
    let mut moon_pts: Vec<(Vec3, f64)> = Vec::with_capacity(N);

    for i in 0..N {
        let dt = (i as i32 - NOW as i32) as f64 * STEP_S;
        let t = SimTime::from_seconds(t0 + dt);
        let s = active_model.0.evaluate(t);
        // Time-varying local frame used only for the alt/az calculation, not for projection.
        let (zen, nor, eas) = observer_local_frame(lat_deg.0, lon_deg.0, s.earth.orientation);

        if sun_path_visible.0 {
            let dir = (s.sun.position_m - s.earth.position_m).normalize();
            let (alt, az) = altitude_azimuth(dir, zen, nor, eas);
            sun_pts.push((sky_point(alt, az), alt));
        }
        if moon_path_visible.0 {
            let dir = (s.moon.position_m - s.earth.position_m).normalize();
            let (alt, az) = altitude_azimuth(dir, zen, nor, eas);
            moon_pts.push((sky_point(alt, az), alt));
        }
    }

    // Rise-aligned arc: one complete rise-to-rise cycle containing "now".
    // Bright above horizon, faint ghost below; endpoints pinned exactly on horizon ring.
    if draw_arcs {
        if sun_path_visible.0 && !sun_pts.is_empty() {
            let alts: Vec<f64> = sun_pts.iter().map(|p| p.1).collect();
            let (mut start, mut end, has_r1, has_r2) = find_rise_window(&alts, NOW);
            cap_rise_window(&mut start, &mut end, has_r1, has_r2, NOW, N, &sun_pts, frame.east, frame.position);
            let hz1 = has_r1.then(|| horizon_cross_pt(
                sun_pts[start].0, sun_pts[start + 1].0,
                sun_pts[start].1, sun_pts[start + 1].1, frame.position, arc_r));
            let hz2 = has_r2.then(|| horizon_cross_pt(
                sun_pts[end].0, sun_pts[end + 1].0,
                sun_pts[end].1, sun_pts[end + 1].1, frame.position, arc_r));
            draw_rise_arc(&mut gizmos, &sun_pts, start, end, hz1, hz2,
                frame.position, arc_r,
                Color::srgba(1.00, 0.75, 0.15, 0.82),
                Color::srgba(1.00, 0.75, 0.15, 0.18));
        }
        if moon_path_visible.0 && !moon_pts.is_empty() {
            let alts: Vec<f64> = moon_pts.iter().map(|p| p.1).collect();
            let (mut start, mut end, has_r1, has_r2) = find_rise_window(&alts, NOW);
            cap_rise_window(&mut start, &mut end, has_r1, has_r2, NOW, N, &moon_pts, frame.east, frame.position);
            let hz1 = has_r1.then(|| horizon_cross_pt(
                moon_pts[start].0, moon_pts[start + 1].0,
                moon_pts[start].1, moon_pts[start + 1].1, frame.position, arc_r));
            let hz2 = has_r2.then(|| horizon_cross_pt(
                moon_pts[end].0, moon_pts[end + 1].0,
                moon_pts[end].1, moon_pts[end + 1].1, frame.position, arc_r));
            draw_rise_arc(&mut gizmos, &moon_pts, start, end, hz1, hz2,
                frame.position, arc_r,
                Color::srgba(0.55, 0.68, 0.95, 0.82),
                Color::srgba(0.55, 0.68, 0.95, 0.18));
        }
    }

    // Current-position dot for each visible body (always follows path switch alone).
    let s_now = &sim_state.0;
    let (zen, nor, eas) = observer_local_frame(lat_deg.0, lon_deg.0, s_now.earth.orientation);

    if sun_path_visible.0 {
        let dir = (s_now.sun.position_m - s_now.earth.position_m).normalize();
        let (alt, az) = altitude_azimuth(dir, zen, nor, eas);
        let pt = sky_point(alt, az);
        let normal = (pt - frame.position).normalize();
        draw_ring(&mut gizmos, pt, normal, arc_r * 0.045, 12, Color::srgba(1.0, 0.9, 0.3, 0.95));
    }
    if moon_path_visible.0 {
        let dir = (s_now.moon.position_m - s_now.earth.position_m).normalize();
        let (alt, az) = altitude_azimuth(dir, zen, nor, eas);
        let pt = sky_point(alt, az);
        let normal = (pt - frame.position).normalize();
        draw_ring(&mut gizmos, pt, normal, arc_r * 0.04, 12, Color::srgba(0.7, 0.8, 1.0, 0.95));
    }
}

// ── Cardinal direction labels on the horizon ring ────────────────────────────

/// N / E / S / W label placed on the horizon ring for the surface observer.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum CardinalLabel { N, E, S, W }

/// Spawn the four hidden text entities once at startup.
pub fn spawn_cardinal_labels(mut commands: Commands) {
    for dir in [CardinalLabel::N, CardinalLabel::E, CardinalLabel::S, CardinalLabel::W] {
        let (text, color) = match dir {
            CardinalLabel::N => ("N", Color::srgb(0.40, 0.65, 1.00)),
            CardinalLabel::E => ("E", Color::srgb(0.85, 0.85, 0.85)),
            CardinalLabel::S => ("S", Color::srgb(1.00, 0.40, 0.30)),
            CardinalLabel::W => ("W", Color::srgb(0.85, 0.85, 0.85)),
        };
        commands.spawn((
            Text::new(text),
            TextFont { font_size: 13.0, ..default() },
            TextColor(color),
            Node { position_type: PositionType::Absolute, ..default() },
            ZIndex(175),
            Visibility::Hidden,
            dir,
        ));
    }
}

/// Project the four horizon-ring cardinal points to screen space each frame.
/// Labels are hidden when the horizon overlay is off, when a point is off-screen,
/// or when the observer is at a pole that makes N or S degenerate.
pub fn update_cardinal_labels(
    visible: Res<HorizonVisible>,
    lat_deg: Res<ObserverLatDeg>,
    frame: Res<crate::camera::controller::SurfaceWorldFrame>,
    camera_q: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut labels: Query<(&CardinalLabel, &mut Node, &mut Visibility)>,
) {
    if !visible.0 || frame.earth_r < 1e-6 {
        for (_, _, mut v) in labels.iter_mut() { *v = Visibility::Hidden; }
        return;
    }
    let Ok((camera, cam_gt)) = camera_q.get_single() else { return };
    let Ok(window) = windows.get_single() else { return };
    let win_size = Vec2::new(window.width(), window.height());
    let arc_r = frame.earth_r * 2.2;
    let lat = lat_deg.0;

    for (dir, mut node, mut vis) in labels.iter_mut() {
        // N is degenerate at the north pole; S is degenerate at the south pole.
        let pole_hidden = (*dir == CardinalLabel::N && lat >= 89.0)
            || (*dir == CardinalLabel::S && lat <= -89.0);
        if pole_hidden {
            *vis = Visibility::Hidden;
            continue;
        }
        let world_pos = match dir {
            CardinalLabel::N => frame.position + frame.north * arc_r,
            CardinalLabel::E => frame.position + frame.east  * arc_r,
            CardinalLabel::S => frame.position - frame.north * arc_r,
            CardinalLabel::W => frame.position - frame.east  * arc_r,
        };
        match camera.world_to_viewport(cam_gt, world_pos) {
            Ok(vp) if vp.x > 5.0 && vp.y > 5.0
                   && vp.x < win_size.x - 5.0
                   && vp.y < win_size.y - 5.0 => {
                node.left = Val::Px(vp.x - 6.0);
                node.top  = Val::Px(vp.y - 8.0);
                *vis = Visibility::Inherited;
            }
            _ => { *vis = Visibility::Hidden; }
        }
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
    let moon_disc  = meshes.add(Circle::new(1.0).mesh().resolution(1440));

    commands.spawn((
        Mesh3d(earth_disc),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.72, 0.45, 0.90, 0.07),
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            double_sided: true,
            unlit: true,
            ..default()
        })),
        Transform::default(),
        Visibility::Hidden,
        EclipticPlaneMesh,
        RenderLayers::layer(0),
    ));

    commands.spawn((
        Mesh3d(moon_disc),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.22, 0.80, 0.78, 0.07),
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            double_sided: true,
            unlit: true,
            ..default()
        })),
        Transform::default(),
        Visibility::Hidden,
        LunarNodePlaneMesh,
        RenderLayers::layer(0),
    ));
}

// ── Eclipse shadow cones ──────────────────────────────────────────────────────

/// Tags each of the four persistent shadow-cone mesh entities.
#[derive(Component)]
pub struct ShadowConeMesh {
    pub is_moon:  bool,
    pub is_umbra: bool,
}

/// Schematic penumbra frustum radii ratios (far-end / near-end).
/// These are visual approximations; the actual ratio varies with orbital distance.
const SOLAR_PENUMBRA_RATIO: f32 = 2.2;
const LUNAR_PENUMBRA_RATIO: f32 = 1.8;

/// Spawn four persistent mesh entities: two umbra cones (Moon + Earth) and
/// two penumbra frustums (Moon/solar amber + Earth/lunar blue).
pub fn spawn_shadow_cones(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let umbra_mesh = meshes.add(Cone { radius: 1.0, height: 1.0 });

    // Penumbra frustums: radius_top = 1 (small, near caster), radius_bottom = ratio (wide end).
    let solar_pen_mesh = meshes.add(ConicalFrustum {
        radius_top:    1.0,
        radius_bottom: SOLAR_PENUMBRA_RATIO,
        height:        1.0,
    });
    let lunar_pen_mesh = meshes.add(ConicalFrustum {
        radius_top:    1.0,
        radius_bottom: LUNAR_PENUMBRA_RATIO,
        height:        1.0,
    });

    for is_moon in [true, false] {
        // Umbra: cool blue-grey, relatively opaque at eclipse
        let umbra_mat = materials.add(StandardMaterial {
            base_color:   Color::srgba(0.18, 0.18, 0.26, 0.22),
            alpha_mode:   AlphaMode::Blend,
            double_sided: true,
            cull_mode:    None,
            unlit:        true,
            ..default()
        });
        commands.spawn((
            Mesh3d(umbra_mesh.clone()),
            MeshMaterial3d(umbra_mat),
            Transform::default(),
            Visibility::Hidden,
            ShadowConeMesh { is_moon, is_umbra: true },
            RenderLayers::layer(0),
        ));

        // Penumbra: amber (solar / Moon casts) or deep blue (lunar / Earth casts)
        let pen_color = if is_moon {
            Color::srgba(0.88, 0.72, 0.18, 0.08)
        } else {
            Color::srgba(0.18, 0.36, 0.92, 0.08)
        };
        let pen_mesh = if is_moon { solar_pen_mesh.clone() } else { lunar_pen_mesh.clone() };
        let pen_mat = materials.add(StandardMaterial {
            base_color:   pen_color,
            alpha_mode:   AlphaMode::Blend,
            double_sided: true,
            cull_mode:    None,
            unlit:        true,
            ..default()
        });
        commands.spawn((
            Mesh3d(pen_mesh),
            MeshMaterial3d(pen_mat),
            Transform::default(),
            Visibility::Hidden,
            ShadowConeMesh { is_moon, is_umbra: false },
            RenderLayers::layer(0),
        ));
    }
}

/// Reposition all four shadow-cone mesh entities each frame.
/// Umbra colour/alpha and penumbra colour/alpha both brighten during an active eclipse.
pub fn update_shadow_cone_transforms(
    visible: Res<EclipseShadowsVisible>,
    eclipse: Res<CurrentEclipseData>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut cones: Query<(&ShadowConeMesh, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>)>,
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

    // Ecliptic unit-vector → Bevy: (x,y,z)_ecl → (x,z,−y)_bevy
    let to_bevy_dir = |v: DVec3| -> Vec3 {
        Vec3::new(v.x as f32, v.z as f32, -v.y as f32).normalize_or_zero()
    };

    let moon_shadow_dir  = to_bevy_dir(data.moon_shadow.axis);
    let earth_shadow_dir = to_bevy_dir(data.earth_shadow.axis);

    let dp = scale.display_per_m as f32;
    let mf = scale.moon_distance_factor as f32;
    let moon_umbra_len  = data.moon_shadow.umbra_tip_dist  as f32 * dp * mf;
    let earth_umbra_len = data.earth_shadow.umbra_tip_dist as f32 * dp * mf;

    // Penumbra extends to just past the receiver body.
    let moon_earth_dist  = (earth_b - moon_b).length();
    let moon_pen_len  = moon_earth_dist * 1.1;
    let earth_pen_len = moon_earth_dist * 1.3;

    for (cone, mut transform, mut vis, mat_handle) in cones.iter_mut() {
        let is_eclipse = if cone.is_moon { data.kind.is_solar() } else { data.kind.is_lunar() };

        if let Some(mat) = mats.get_mut(&mat_handle.0) {
            if cone.is_umbra {
                let alpha = if is_eclipse { 0.58 } else { 0.22 };
                mat.base_color = Color::srgba(0.18, 0.18, 0.26, alpha);
            } else {
                let (r, g, b) = if cone.is_moon { (0.88, 0.72, 0.18) } else { (0.18, 0.36, 0.92) };
                let alpha = if is_eclipse { 0.26 } else { 0.08 };
                mat.base_color = Color::srgba(r, g, b, alpha);
            }
        }

        let (base_pos, shadow_dir, length, base_r) = if cone.is_moon {
            let l = if cone.is_umbra { moon_umbra_len  } else { moon_pen_len  };
            (moon_b,  moon_shadow_dir,  l, scale.moon_radius)
        } else {
            let l = if cone.is_umbra { earth_umbra_len } else { earth_pen_len };
            (earth_b, earth_shadow_dir, l, scale.earth_radius)
        };

        if shadow_dir.length_squared() < 0.5 || length < 1e-6 {
            *vis = Visibility::Hidden;
            continue;
        }

        let far_pos = base_pos + shadow_dir * length;

        let rotation = if cone.is_umbra {
            // Cone: tip at local +Y/2, base at −Y/2 → point +Y in shadow direction.
            Quat::from_rotation_arc(Vec3::Y, shadow_dir)
        } else {
            // Frustum: small end (radius_top) at +Y/2, large end at −Y/2.
            // Point +Y *against* shadow direction so the small end is at the caster.
            Quat::from_rotation_arc(Vec3::Y, -shadow_dir)
        };

        *transform = Transform {
            translation: (base_pos + far_pos) * 0.5,
            rotation,
            scale: Vec3::new(base_r, length, base_r),
        };
        *vis = Visibility::Visible;
    }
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
    config.line_width = 1.2;
}

/// Gizmo group for sky-path arcs.  depth_bias = -1.0 ensures arc segments
/// render in front of the Earth mesh so underground ghost arcs are visible.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct PathOverlayGizmos;

pub fn configure_path_overlay_gizmos(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<PathOverlayGizmos>();
    config.depth_bias = -1.0;
}

/// Draw the Moon orbit ring in the surface observer window.
/// Only the Moon orbit is shown — all other overlays are suppressed by render layers.
pub fn draw_moon_orbit_surface(
    mut gizmos: Gizmos<SurfaceViewGizmos>,
    surface_active: Res<SurfaceWindowActive>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    overrides: Res<ExperimentOverrides>,
) {
    if !surface_active.0 { return; }

    let state      = &sim_state.0;
    let earth_pos  = scale.ecliptic_to_bevy(state.earth.position_m);
    let moon_offset = state.moon.position_m - state.earth.position_m;
    let moon_pos   = earth_pos + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);
    let emb_offset = state.emb_position_m - state.earth.position_m;
    let emb_pos    = earth_pos + scale.ecliptic_offset_to_bevy(emb_offset, scale.moon_distance_factor);
    let moon_vec    = moon_pos - emb_pos;
    let moon_dir    = moon_vec.normalize_or_zero();
    let moon_r_disp = moon_vec.length();
    let kep_normal  = moon_orbit_normal_bevy(overrides.moon_inclination_rad() as f32, state.moon_omega_rad as f32);
    let ring_normal = (kep_normal - moon_dir * moon_dir.dot(kep_normal)).normalize_or_zero();
    draw_ring(&mut gizmos, emb_pos, ring_normal, moon_r_disp, 360,
        Color::srgba(0.50, 0.50, 0.85, 0.45));
}

/// Amber crosshair at the EMB, body-position dot markers (Sun/Earth/Moon), and
/// Earth + Moon trailing paths. Shown automatically whenever following EMB; no toggle.
pub fn draw_barycentre(
    mut gizmos: Gizmos,
    follow: Res<CameraFollowTarget>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    bodies: Query<(&BodyMarker, &Transform)>,
    trail: Res<BarycentreTrailData>,
) {
    if *follow != CameraFollowTarget::Emb { return; }
    let state      = &sim_state.0;
    let sun_pos    = scale.ecliptic_to_bevy(state.sun.position_m);
    let earth_pos  = scale.ecliptic_to_bevy(state.earth.position_m);
    let emb_offset = state.emb_position_m - state.earth.position_m;
    let emb_pos    = earth_pos + scale.ecliptic_offset_to_bevy(emb_offset, scale.moon_distance_factor);
    let moon_offset = state.moon.position_m - state.earth.position_m;
    let moon_pos   = earth_pos + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);

    let earth_r = bodies
        .iter()
        .find(|(m, _)| m.0 == BodyId::Earth)
        .map(|(_, t)| t.scale.x)
        .unwrap_or(1.0);

    // ── EMB crosshair — same style and size as body centre dots ──────────────
    let dot   = earth_r * 0.08;
    let amber = Color::srgba(1.00, 0.72, 0.10, 0.90);
    gizmos.line(emb_pos - Vec3::X * dot, emb_pos + Vec3::X * dot, amber);
    gizmos.line(emb_pos - Vec3::Z * dot, emb_pos + Vec3::Z * dot, amber);

    // ── Earth and Moon trailing paths ─────────────────────────────────────────
    // Stored points are raw (no display_origin). Subtract current origin each
    // frame so the arc follows the EMB's heliocentric orbit correctly.
    // The leading segment always connects the last stored sample to the current
    // body position so the trail pen never lags behind the body.
    let origin        = scale.display_origin;
    let earth_trail_c = Color::srgba(0.35, 0.65, 1.00, 0.55);
    let moon_trail_c  = Color::srgba(0.80, 0.80, 0.90, 0.40);
    let pts: Vec<_> = trail.pts.iter().collect();
    for w in pts.windows(2) {
        gizmos.line(w[0].earth - origin, w[1].earth - origin, earth_trail_c);
        gizmos.line(w[0].moon  - origin, w[1].moon  - origin, moon_trail_c);
    }
    if let Some(last) = pts.last() {
        gizmos.line(last.earth - origin, earth_pos, earth_trail_c);
        gizmos.line(last.moon  - origin, moon_pos,  moon_trail_c);
    }

    // ── Tiny centre-point markers at each body (body meshes hidden in EMB mode)
    // Labels (Sun/Earth/Moon text) are enabled on EMB entry; these dots serve as
    // visual anchors for the labels.
    gizmos.line(sun_pos   - Vec3::X * dot, sun_pos   + Vec3::X * dot, Color::srgba(1.00, 0.92, 0.42, 0.90));
    gizmos.line(sun_pos   - Vec3::Z * dot, sun_pos   + Vec3::Z * dot, Color::srgba(1.00, 0.92, 0.42, 0.90));
    gizmos.line(earth_pos - Vec3::X * dot, earth_pos + Vec3::X * dot, Color::srgba(0.35, 0.65, 1.00, 0.90));
    gizmos.line(earth_pos - Vec3::Z * dot, earth_pos + Vec3::Z * dot, Color::srgba(0.35, 0.65, 1.00, 0.90));
    gizmos.line(moon_pos  - Vec3::X * dot, moon_pos  + Vec3::X * dot, Color::srgba(0.70, 0.70, 0.78, 0.90));
    gizmos.line(moon_pos  - Vec3::Z * dot, moon_pos  + Vec3::Z * dot, Color::srgba(0.70, 0.70, 0.78, 0.90));
}

/// Positions the "EMB" text label at the barycentre screen position.
/// Shown whenever the camera is following the EMB, regardless of overlay toggles.
pub fn update_emb_label(
    camera_q: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    follow: Res<crate::camera::controller::CameraFollowTarget>,
    mut labels: Query<(&mut Node, &mut Visibility), With<EmbLabel>>,
) {
    let Ok((mut node, mut vis)) = labels.get_single_mut() else { return; };
    if *follow != crate::camera::controller::CameraFollowTarget::Emb {
        *vis = Visibility::Hidden;
        return;
    }
    let Ok((camera, camera_gt)) = camera_q.get_single() else {
        *vis = Visibility::Hidden;
        return;
    };
    let state      = &sim_state.0;
    let earth_pos  = scale.ecliptic_to_bevy(state.earth.position_m);
    let emb_offset = state.emb_position_m - state.earth.position_m;
    let emb_pos    = earth_pos + scale.ecliptic_offset_to_bevy(emb_offset, scale.moon_distance_factor);
    match camera.world_to_viewport(camera_gt, emb_pos) {
        Ok(vp) => {
            node.left = Val::Px(vp.x + 8.0);
            node.top  = Val::Px(vp.y - 20.0);
            *vis = Visibility::Visible;
        }
        Err(_) => { *vis = Visibility::Hidden; }
    }
}

const BARY_TRAIL_SAMPLE_S: f64 = 0.5 * 86_400.0;
const BARY_TRAIL_MAX: usize = 180; // 90 days at 0.5-day sampling (~3.3 Moon orbits, ~1/4 of EMB orbit)

struct BaryTrailPt { earth: Vec3, moon: Vec3 }

#[derive(Resource, Default)]
pub struct BarycentreTrailData {
    pts: VecDeque<BaryTrailPt>,
    last_secs: f64,
}

pub fn accumulate_barycentre_trail(
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    mut trail: ResMut<BarycentreTrailData>,
) {
    let t = sim_state.0.time.seconds;
    if (t - trail.last_secs).abs() < BARY_TRAIL_SAMPLE_S { return; }
    trail.last_secs = t;
    let state = &sim_state.0;
    // Store raw positions (ecliptic_raw, no display_origin subtracted) so points
    // remain correct as display_origin shifts with the EMB's heliocentric motion.
    // draw_barycentre subtracts the current display_origin at render time.
    let earth_raw   = scale.ecliptic_raw(state.earth.position_m);
    let moon_offset = state.moon.position_m - state.earth.position_m;
    let moon_raw    = earth_raw + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);
    trail.pts.push_back(BaryTrailPt { earth: earth_raw, moon: moon_raw });
    while trail.pts.len() > BARY_TRAIL_MAX { trail.pts.pop_front(); }
}

// ── EMB mode ──────────────────────────────────────────────────────────────────

/// Tracks whether EMB-follow mode is currently active so manage_emb_mode can detect transitions.
#[derive(Resource, Default)]
pub struct EmbModeActive(pub bool);

/// Snapshot of all visibility resource states captured on EMB-mode entry.
/// Restored verbatim when the user leaves EMB mode.
#[derive(Resource, Default, Clone)]
pub struct EmbModeSnapshot {
    labels:          bool,
    rot_axes:        bool,
    equator:         bool,
    terminator:      bool,
    inertial:        bool,
    sun_rays:        bool,
    observer:        bool,
    tropics:         bool,
    geo_grid:        bool,
    utc_meridian:    bool,
    date_line:       bool,
    ecliptic:        bool,
    earth_eq:        bool,
    lun_nodes:       bool,
    horizon:         bool,
    sun_path:        bool,
    moon_path:       bool,
    month_labels:    bool,
    eclipse_shadows: bool,
    moon_phase:      bool,
    body_lines:      bool,
    orbits:          bool,
}

#[derive(SystemParam)]
pub struct EmbVisMut<'w> {
    labels:          ResMut<'w, LabelsVisible>,
    rot_axes:        ResMut<'w, RotationAxesVisible>,
    equator:         ResMut<'w, EquatorVisible>,
    terminator:      ResMut<'w, TerminatorVisible>,
    inertial:        ResMut<'w, InertialRefVisible>,
    sun_rays:        ResMut<'w, SunRaysVisible>,
    observer:        ResMut<'w, ObserverVisible>,
    tropics:         ResMut<'w, TropicsLatLinesVisible>,
    geo_grid:        ResMut<'w, GeoGridVisible>,
    utc_meridian:    ResMut<'w, UtcMeridianVisible>,
    date_line:       ResMut<'w, DateLineVisible>,
    ecliptic:        ResMut<'w, EclipticPlaneVisible>,
    earth_eq:        ResMut<'w, EarthEqPlaneVisible>,
    lun_nodes:       ResMut<'w, LunarNodesVisible>,
    horizon:         ResMut<'w, HorizonVisible>,
    sun_path:        ResMut<'w, SunPathVisible>,
    moon_path:       ResMut<'w, MoonPathVisible>,
    month_labels:    ResMut<'w, MonthLabelsVisible>,
    eclipse_shadows: ResMut<'w, EclipseShadowsVisible>,
    moon_phase:      ResMut<'w, MoonPhaseVisible>,
    body_lines:      ResMut<'w, BodyLinesVisible>,
    orbits:          ResMut<'w, OrbitsVisible>,
}

/// On CameraFollowTarget::Emb entry: snapshot all visibility states, suppress everything
/// except body lines and orbit rings, hide body sphere meshes.
/// On exit: restore snapshot and un-hide spheres, clear trail buffer.
pub fn manage_emb_mode(
    follow: Res<CameraFollowTarget>,
    mut active: ResMut<EmbModeActive>,
    mut snap: ResMut<EmbModeSnapshot>,
    mut trail: ResMut<BarycentreTrailData>,
    mut vis: EmbVisMut,
    mut bodies: Query<&mut Visibility, With<BodyMarker>>,
) {
    if !follow.is_changed() { return; }
    let is_emb = *follow == CameraFollowTarget::Emb;
    if is_emb == active.0 { return; }

    if is_emb {
        *snap = EmbModeSnapshot {
            labels:          vis.labels.0,
            rot_axes:        vis.rot_axes.0,
            equator:         vis.equator.0,
            terminator:      vis.terminator.0,
            inertial:        vis.inertial.0,
            sun_rays:        vis.sun_rays.0,
            observer:        vis.observer.0,
            tropics:         vis.tropics.0,
            geo_grid:        vis.geo_grid.0,
            utc_meridian:    vis.utc_meridian.0,
            date_line:       vis.date_line.0,
            ecliptic:        vis.ecliptic.0,
            earth_eq:        vis.earth_eq.0,
            lun_nodes:       vis.lun_nodes.0,
            horizon:         vis.horizon.0,
            sun_path:        vis.sun_path.0,
            moon_path:       vis.moon_path.0,
            month_labels:    vis.month_labels.0,
            eclipse_shadows: vis.eclipse_shadows.0,
            moon_phase:      vis.moon_phase.0,
            body_lines:      vis.body_lines.0,
            orbits:          vis.orbits.0,
        };
        vis.rot_axes.0        = false;
        vis.equator.0         = false;
        vis.terminator.0      = false;
        vis.inertial.0        = false;
        vis.sun_rays.0        = false;
        vis.observer.0        = false;
        vis.tropics.0         = false;
        vis.geo_grid.0        = false;
        vis.utc_meridian.0    = false;
        vis.date_line.0       = false;
        vis.ecliptic.0        = false;
        vis.earth_eq.0        = false;
        vis.lun_nodes.0       = false;
        vis.horizon.0         = false;
        vis.sun_path.0        = false;
        vis.moon_path.0       = false;
        vis.month_labels.0    = false;
        vis.eclipse_shadows.0 = false;
        vis.moon_phase.0      = false;
        vis.labels.0          = true;
        vis.body_lines.0      = true;
        vis.orbits.0          = true;
        trail.pts.clear();
        trail.last_secs = 0.0;
        for mut bv in bodies.iter_mut() { *bv = Visibility::Hidden; }
        active.0 = true;
    } else {
        vis.labels.0          = snap.labels;
        vis.rot_axes.0        = snap.rot_axes;
        vis.equator.0         = snap.equator;
        vis.terminator.0      = snap.terminator;
        vis.inertial.0        = snap.inertial;
        vis.sun_rays.0        = snap.sun_rays;
        vis.observer.0        = snap.observer;
        vis.tropics.0         = snap.tropics;
        vis.geo_grid.0        = snap.geo_grid;
        vis.utc_meridian.0    = snap.utc_meridian;
        vis.date_line.0       = snap.date_line;
        vis.ecliptic.0        = snap.ecliptic;
        vis.earth_eq.0        = snap.earth_eq;
        vis.lun_nodes.0       = snap.lun_nodes;
        vis.horizon.0         = snap.horizon;
        vis.sun_path.0        = snap.sun_path;
        vis.moon_path.0       = snap.moon_path;
        vis.month_labels.0    = snap.month_labels;
        vis.eclipse_shadows.0 = snap.eclipse_shadows;
        vis.moon_phase.0      = snap.moon_phase;
        vis.body_lines.0      = snap.body_lines;
        vis.orbits.0          = snap.orbits;
        for mut bv in bodies.iter_mut() { *bv = Visibility::Inherited; }
        trail.pts.clear();
        trail.last_secs = 0.0;
        active.0 = false;
    }
}

