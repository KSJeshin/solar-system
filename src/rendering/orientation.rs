use bevy::prelude::*;
use bevy::render::{
    camera::{Camera, ClearColorConfig, RenderTarget},
    render_asset::RenderAssetUsages,
    render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
    view::RenderLayers,
};
use crate::camera::controller::OrbitCamera;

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

#[derive(Resource)]
pub struct UtcMeridianVisible(pub bool);
impl Default for UtcMeridianVisible { fn default() -> Self { Self(true) } }

#[derive(Resource)]
pub struct DateLineVisible(pub bool);
impl Default for DateLineVisible { fn default() -> Self { Self(false) } }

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

/// Earth-Moon Barycentre (EMB) marker — amber crosshair at the centre-of-mass point.
#[derive(Resource)]
pub struct BarycentreVisible(pub bool);
impl Default for BarycentreVisible { fn default() -> Self { Self(false) } }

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

// ── New viewport-corner overlay orb ──────────────────────────────────────────

const ORB_SIZE: u32 = 160;
const ORB_CAM_DIST: f32 = 2.5;
const ORB_RING_R: f32 = 0.65;

#[derive(Component)]
pub struct OrientationOrbMiniCam;

#[derive(Component)]
pub struct OrientationOrbOverlay;

pub fn spawn_orb_overlay(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    right_panel_px: Res<RightPanelPx>,
) {
    // Render-target image
    let size = Extent3d { width: ORB_SIZE, height: ORB_SIZE, depth_or_array_layers: 1 };
    let pixel_count = (ORB_SIZE * ORB_SIZE * 4) as usize;
    let fill: Vec<u8> = (0..pixel_count).map(|i| match i % 4 {
        0 => 10, 1 => 13, 2 => 23, _ => 255,
    }).collect();
    let mut rt_image = Image::new(size, TextureDimension::D2, fill, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
    rt_image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING
        | TextureUsages::COPY_DST
        | TextureUsages::RENDER_ATTACHMENT;
    let img_handle = images.add(rt_image);

    let orb_layer = RenderLayers::layer(2);

    // Mini camera — renders ONLY layer 2 to the off-screen image
    commands.spawn((
        Camera3d::default(),
        Camera {
            target: RenderTarget::Image(img_handle.clone().into()),
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::srgb(0.04, 0.05, 0.09)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, ORB_CAM_DIST),
        orb_layer.clone(),
        OrientationOrbMiniCam,
    ));

    // Ring meshes — identical handle, different transforms
    let ring_mesh = meshes.add(Annulus::new(ORB_RING_R - 0.04, ORB_RING_R).mesh().resolution(64));

    // Ecliptic equatorial ring: Annulus default = XY plane (normal +Z); rotate to XZ plane (normal +Y)
    commands.spawn((
        Mesh3d(ring_mesh.clone()),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.55, 0.70, 1.0, 0.9),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })),
        Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        orb_layer.clone(),
    ));

    // 0° meridian ring: XY plane (normal +Z) — identity transform
    commands.spawn((
        Mesh3d(ring_mesh.clone()),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.82, 0.28, 0.75),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })),
        Transform::default(),
        orb_layer.clone(),
    ));

    // 90° meridian ring: YZ plane (normal +X) — rotate 90° around Y
    commands.spawn((
        Mesh3d(ring_mesh),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.50, 0.55, 0.75, 0.50),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })),
        Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
        orb_layer.clone(),
    ));

    // Pole markers
    let pole_r = 0.06_f32;
    let pole_mesh = meshes.add(Sphere::new(pole_r).mesh());
    commands.spawn((
        Mesh3d(pole_mesh.clone()),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.55, 0.65, 1.0),
            unlit: true,
            ..default()
        })),
        Transform::from_xyz(0.0, ORB_RING_R + pole_r, 0.0),
        orb_layer.clone(),
    ));
    commands.spawn((
        Mesh3d(pole_mesh),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.50, 0.42),
            unlit: true,
            ..default()
        })),
        Transform::from_xyz(0.0, -(ORB_RING_R + pole_r), 0.0),
        orb_layer,
    ));

    // UI overlay node — absolutely positioned at top-right of the 3D viewport
    let sz = ORB_SIZE as f32;
    commands.spawn((
        ImageNode::new(img_handle),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(right_panel_px.0 + 8.0),
            top: Val::Px(8.0),
            width: Val::Px(sz),
            height: Val::Px(sz),
            ..default()
        },
        ZIndex(100),
        OrientationOrbOverlay,
    ));
}

/// Sync the mini camera's transform to OrbitCamera orientation every PostUpdate.
pub fn sync_orb_mini_camera(
    orbit_cam: Res<OrbitCamera>,
    visible: Res<OrientationVisible>,
    mut cam_q: Query<&mut Transform, With<OrientationOrbMiniCam>>,
    mut overlay_q: Query<&mut Visibility, With<OrientationOrbOverlay>>,
) {
    if let Ok(mut vis) = overlay_q.get_single_mut() {
        *vis = if visible.0 { Visibility::Visible } else { Visibility::Hidden };
    }
    if !visible.0 { return; }
    if let Ok(mut tf) = cam_q.get_single_mut() {
        let rot = Quat::from_rotation_y(orbit_cam.yaw) * Quat::from_rotation_x(-orbit_cam.pitch);
        tf.translation = rot * Vec3::new(0.0, 0.0, ORB_CAM_DIST);
        tf.rotation = rot;
    }
}

/// Reposition the overlay when the right panel width changes.
pub fn update_orb_overlay_position(
    right_panel_px: Res<RightPanelPx>,
    mut q: Query<&mut Node, With<OrientationOrbOverlay>>,
) {
    if !right_panel_px.is_changed() { return; }
    if let Ok(mut node) = q.get_single_mut() {
        node.right = Val::Px(right_panel_px.0 + 8.0);
    }
}
