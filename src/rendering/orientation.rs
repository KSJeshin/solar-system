use std::f32::consts::TAU;
use bevy::prelude::*;
use bevy::gizmos::config::{GizmoConfigGroup, GizmoConfigStore};
use bevy::window::PrimaryWindow;
use crate::camera::controller::{MainCamera, OrbitCamera};

// ── Per-frame visibility toggles ─────────────────────────────────────────────

#[derive(Resource)]
pub struct OrientationVisible(pub bool);
impl Default for OrientationVisible { fn default() -> Self { Self(true) } }

#[derive(Resource)]
pub struct OrbitsVisible(pub bool);
impl Default for OrbitsVisible { fn default() -> Self { Self(false) } }

#[derive(Resource)]
pub struct RotationAxesVisible(pub bool);
impl Default for RotationAxesVisible { fn default() -> Self { Self(true) } }

#[derive(Resource)]
pub struct EquatorVisible(pub bool);
impl Default for EquatorVisible { fn default() -> Self { Self(false) } }

#[derive(Resource)]
pub struct BodyLinesVisible(pub bool);
impl Default for BodyLinesVisible { fn default() -> Self { Self(true) } }

#[derive(Resource)]
pub struct TerminatorVisible(pub bool);
impl Default for TerminatorVisible { fn default() -> Self { Self(true) } }

/// Arrow from Earth pointing at the vernal equinox (ecliptic +X), fixed in inertial space.
/// Used in L-02 to show that one sidereal rotation restores star alignment before solar noon.
#[derive(Resource)]
pub struct InertialRefVisible(pub bool);
impl Default for InertialRefVisible { fn default() -> Self { Self(false) } }

#[derive(Resource)]
pub struct SunRaysVisible(pub bool);
impl Default for SunRaysVisible { fn default() -> Self { Self(false) } }

#[derive(Resource)]
pub struct ObserverVisible(pub bool);
impl Default for ObserverVisible { fn default() -> Self { Self(true) } }

/// Observer surface latitude in degrees (−90 south … +90 north). Default: equator.
#[derive(Resource)]
pub struct ObserverLatDeg(pub f64);
impl Default for ObserverLatDeg { fn default() -> Self { Self(0.0) } }

/// Observer surface longitude in degrees (0 … 360 east). Default: prime meridian.
#[derive(Resource)]
pub struct ObserverLonDeg(pub f64);
impl Default for ObserverLonDeg { fn default() -> Self { Self(0.0) } }

// Phase 4.2 — geographic overlays
#[derive(Resource)]
pub struct TropicsLatLinesVisible(pub bool);
impl Default for TropicsLatLinesVisible { fn default() -> Self { Self(false) } }

#[derive(Resource)]
pub struct GeoGridVisible(pub bool);
impl Default for GeoGridVisible { fn default() -> Self { Self(false) } }

// Phase 4.3 — orbital planes
#[derive(Resource)]
pub struct EclipticPlaneVisible(pub bool);
impl Default for EclipticPlaneVisible { fn default() -> Self { Self(false) } }

#[derive(Resource)]
pub struct EarthEqPlaneVisible(pub bool);
impl Default for EarthEqPlaneVisible { fn default() -> Self { Self(false) } }

#[derive(Resource)]
pub struct LunarNodesVisible(pub bool);
impl Default for LunarNodesVisible { fn default() -> Self { Self(false) } }

/// Tracks whether the Orbits overlay was auto-enabled because a plane overlay
/// (Ecliptic or Lunar Nodes) was turned on. Used to auto-disable orbits when
/// all plane overlays are turned off and the user never manually enabled them.
#[derive(Resource, Default)]
pub struct OrbitsAutoEnabled(pub bool);

/// Auto-enable Orbits when Ecliptic or Lunar Node planes are switched on;
/// auto-disable Orbits when all planes are switched off (only if auto-enabled).
pub fn sync_orbit_plane_deps(
    ecliptic: Res<EclipticPlaneVisible>,
    nodes: Res<LunarNodesVisible>,
    mut orbits: ResMut<OrbitsVisible>,
    mut auto_flag: ResMut<OrbitsAutoEnabled>,
) {
    if !ecliptic.is_changed() && !nodes.is_changed() { return; }
    let any_plane = ecliptic.0 || nodes.0;
    if any_plane && !orbits.0 {
        orbits.0 = true;
        auto_flag.0 = true;
    } else if !any_plane && auto_flag.0 {
        orbits.0 = false;
        auto_flag.0 = false;
    }
}

#[derive(Resource)]
pub struct HorizonVisible(pub bool);
impl Default for HorizonVisible { fn default() -> Self { Self(false) } }

#[derive(Resource)]
pub struct SunPathVisible(pub bool);
impl Default for SunPathVisible { fn default() -> Self { Self(false) } }

#[derive(Resource)]
pub struct MoonPathVisible(pub bool);
impl Default for MoonPathVisible { fn default() -> Self { Self(false) } }

#[derive(Resource)]
pub struct MonthLabelsVisible(pub bool);
impl Default for MonthLabelsVisible { fn default() -> Self { Self(false) } }

#[derive(Resource)]
pub struct EclipseShadowsVisible(pub bool);
impl Default for EclipseShadowsVisible { fn default() -> Self { Self(true) } }

/// Month index 1..=12 for orbit label entities.
#[derive(Component, Clone, Copy)]
pub struct MonthLabel(pub u8);

/// Width in logical pixels occupied by the right control panel.
/// Updated by the UI panel toggle system so the orb stays in the top-right
/// corner of the available 3-D viewport area.
/// Default = 256 (panel open: 240 content + 16 toggle strip).
#[derive(Resource)]
pub struct RightPanelPx(pub f32);
impl Default for RightPanelPx { fn default() -> Self { Self(256.0) } }

// ── Custom gizmo groups ───────────────────────────────────────────────────────

/// Orb lines — depth_bias = -1.0 (always in front of all 3-D geometry).
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct OrientationGizmos;

/// Orb background disc — depth_bias = -0.9 (in front of scene, behind orb lines).
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct OrientationBgGizmos;

// ── Label marker components ───────────────────────────────────────────────────

#[derive(Component)]
pub struct NorthLabel;

#[derive(Component)]
pub struct SouthLabel;

// ── Startup ───────────────────────────────────────────────────────────────────

pub fn spawn_orientation_labels(mut commands: Commands) {
    commands.spawn((
        Text::new("N"),
        TextFont { font_size: 11.0, ..default() },
        TextColor(Color::srgb(0.55, 0.65, 1.0)),
        Node { position_type: PositionType::Absolute, ..default() },
        ZIndex(200),
        Visibility::Hidden,
        NorthLabel,
    ));
    commands.spawn((
        Text::new("S"),
        TextFont { font_size: 11.0, ..default() },
        TextColor(Color::srgb(1.0, 0.5, 0.4)),
        Node { position_type: PositionType::Absolute, ..default() },
        ZIndex(200),
        Visibility::Hidden,
        SouthLabel,
    ));
}

// ── System ────────────────────────────────────────────────────────────────────

pub fn draw_orientation_widget(
    mut gizmos:    Gizmos<OrientationGizmos>,
    mut bg_gizmos: Gizmos<OrientationBgGizmos>,
    orbit_cam: Res<OrbitCamera>,
    camera_q: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    right_panel_px: Res<RightPanelPx>,
    windows: Query<&Window, With<PrimaryWindow>>,
    visible: Res<OrientationVisible>,
    mut north_q: Query<(&mut Node, &mut Visibility), (With<NorthLabel>, Without<SouthLabel>)>,
    mut south_q: Query<(&mut Node, &mut Visibility), (With<SouthLabel>, Without<NorthLabel>)>,
) {
    if !visible.0 {
        if let Ok((_, mut v)) = north_q.get_single_mut() { *v = Visibility::Hidden; }
        if let Ok((_, mut v)) = south_q.get_single_mut() { *v = Visibility::Hidden; }
        return;
    }
    let Ok((camera, cam_gt)) = camera_q.get_single() else { return };

    let (_scale, rot, pos) = cam_gt.to_scale_rotation_translation();
    let forward = rot * -Vec3::Z;
    let right   = rot *  Vec3::X;
    let up      = rot *  Vec3::Y;

    // ── Orb centre: top-right of the available 3-D viewport ──────────────────
    // Project a target pixel (corner of the area left of the right panel) into
    // 3-D world space at depth 6 along the camera forward axis.
    const MARGIN: f32 = 90.0; // pixels from the right/top edge of the 3-D area
    const DEPTH:  f32 = 6.0;
    let center = {
        let fallback = pos + forward * DEPTH + right * 2.6 + up * 1.6;
        if let Ok(window) = windows.get_single() {
            let target_px = Vec2::new(
                window.width() - right_panel_px.0 - MARGIN,
                MARGIN,
            );
            if let Ok(ray) = camera.viewport_to_world(cam_gt, target_px) {
                let dir = *ray.direction; // Dir3 derefs to Vec3
                let t   = DEPTH / dir.dot(forward);
                ray.origin + dir * t
            } else {
                fallback
            }
        } else {
            fallback
        }
    };
    let r = 0.155_f32; // compensates for 45°→25° FOV scale-up, then 0.85× original

    // ── Background square ────────────────────────────────────────────────────
    {
        let sq       = r * 1.55; // half-side; covers N/S tips at r*1.32 with margin
        let fill     = Color::srgba(0.04, 0.05, 0.09, 0.88);
        let border_c = Color::srgba(0.22, 0.24, 0.38, 0.72);
        // horizontal scan-lines for a filled appearance
        for i in 0..=40_u32 {
            let t     = i as f32 / 40.0;
            let y_off = sq * (1.0 - 2.0 * t);
            bg_gizmos.line(
                center - right * sq + up * y_off,
                center + right * sq + up * y_off,
                fill,
            );
        }
        // border
        let tl = center - right * sq + up * sq;
        let tr = center + right * sq + up * sq;
        let br = center + right * sq - up * sq;
        let bl = center - right * sq - up * sq;
        bg_gizmos.line(tl, tr, border_c);
        bg_gizmos.line(tr, br, border_c);
        bg_gizmos.line(br, bl, border_c);
        bg_gizmos.line(bl, tl, border_c);
    }

    // ── Orb lines ─────────────────────────────────────────────────────────────
    let main_rot =
        Quat::from_rotation_y(orbit_cam.yaw) * Quat::from_rotation_x(-orbit_cam.pitch);
    let inv = main_rot.inverse();

    let bright = Color::srgba(0.58, 0.62, 0.88, 0.92);
    let dim    = Color::srgba(0.38, 0.40, 0.65, 0.58);

    draw_circ(&mut gizmos, center, inv * Vec3::Y, r, 48, bright); // ecliptic equator
    let lat_r = r * 0.707;
    let lat_h = r * 0.707;
    draw_circ(&mut gizmos, center + inv * Vec3::Y * lat_h, inv * Vec3::Y, lat_r, 32, dim);
    draw_circ(&mut gizmos, center - inv * Vec3::Y * lat_h, inv * Vec3::Y, lat_r, 32, dim);

    draw_circ(&mut gizmos, center, inv * Vec3::Z, r, 48, dim); // meridian 0°
    draw_circ(&mut gizmos, center, inv * Vec3::X, r, 48, dim); // meridian 90°

    let n3 = center + inv * Vec3::Y * (r * 1.32);
    let s3 = center - inv * Vec3::Y * (r * 1.32);
    gizmos.line(s3, n3, Color::srgb(0.52, 0.58, 1.00));
    draw_circ(&mut gizmos, n3, inv * Vec3::Y, r * 0.08, 8, Color::srgb(0.55, 0.65, 1.00));
    draw_circ(&mut gizmos, s3, inv * Vec3::Y, r * 0.08, 8, Color::srgb(1.00, 0.50, 0.42));

    gizmos.line(center, center + inv * Vec3::X * (r * 1.18),
        Color::srgba(1.0, 0.82, 0.28, 0.80));

    // ── N / S label positions ─────────────────────────────────────────────────
    let n_vp = camera.world_to_viewport(cam_gt, n3);
    let s_vp = camera.world_to_viewport(cam_gt, s3);
    match (n_vp, s_vp) {
        (Ok(nv), Ok(sv)) => {
            if let Ok((mut node, mut vis)) = north_q.get_single_mut() {
                node.left = Val::Px(nv.x + 5.0);
                node.top  = Val::Px(nv.y - 13.0);
                *vis = Visibility::Visible;
            }
            if let Ok((mut node, mut vis)) = south_q.get_single_mut() {
                node.left = Val::Px(sv.x + 5.0);
                node.top  = Val::Px(sv.y + 2.0);
                *vis = Visibility::Visible;
            }
        }
        _ => {
            if let Ok((_, mut v)) = north_q.get_single_mut() { *v = Visibility::Hidden; }
            if let Ok((_, mut v)) = south_q.get_single_mut() { *v = Visibility::Hidden; }
        }
    }
}

fn draw_circ<T: GizmoConfigGroup>(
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

pub fn configure_orientation_gizmos(mut store: ResMut<GizmoConfigStore>) {
    store.config_mut::<OrientationGizmos>().0.depth_bias   = -1.0;
    store.config_mut::<OrientationBgGizmos>().0.depth_bias = -0.9;
}
