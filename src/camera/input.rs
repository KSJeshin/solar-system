use bevy::{
    input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel},
    prelude::*,
    window::PrimaryWindow,
};
use super::controller::{CameraMode, CompassDir, OrbitCamera, SurfaceLook, SurfaceTrack, SurfaceWorldFrame};
use crate::astronomy::model::body_state::BodyId;
use crate::rendering::bodies::BodyMarker;
use crate::rendering::orientation::{ObserverLatDeg, ObserverLonDeg};
use crate::rendering::scale::ScaleConfig;
use crate::simulation::{OrbitFreezeActive, SliderDragActive};
use crate::simulation::state::CurrentSimState;

pub fn orbit_input(
    cam_mode: Res<CameraMode>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut motion: EventReader<MouseMotion>,
    mut scroll: EventReader<MouseWheel>,
    mut cam: ResMut<OrbitCamera>,
    mut freeze: ResMut<OrbitFreezeActive>,
    ui_nodes: Query<&Interaction, With<Node>>,
    slide_active: Res<SliderDragActive>,
) {
    // Don't drive orbit camera in surface mode
    if *cam_mode == CameraMode::SurfaceObserver {
        motion.clear();
        scroll.clear();
        return;
    }

    let over_ui = ui_nodes.iter().any(|i| !matches!(i, Interaction::None));
    if over_ui || slide_active.0 {
        motion.clear();
        scroll.clear();
        freeze.0 = false;
        return;
    }

    let left = mouse.pressed(MouseButton::Left);
    let right = mouse.pressed(MouseButton::Right);
    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);

    // Freeze simulation during any camera manipulation: orbit, pan, or zoom.
    freeze.0 = left || right || !scroll.is_empty();

    if left {
        for e in motion.read() {
            if ctrl {
                // Ctrl + left drag = pan (matches macOS three-finger drag + Ctrl)
                let (right_dir, up_dir) = camera_right_up(&cam);
                let speed = cam.distance * 0.0012;
                cam.target -= right_dir * e.delta.x * speed;
                cam.target += up_dir * e.delta.y * speed;
            } else {
                // Orbit
                cam.yaw   -= e.delta.x * 0.005;
                cam.pitch += e.delta.y * 0.005; // unclamped — full sphere rotation
            }
        }
    } else if right {
        for e in motion.read() {
            let (right_dir, up_dir) = camera_right_up(&cam);
            let speed = cam.distance * 0.0012;
            cam.target -= right_dir * e.delta.x * speed;
            cam.target += up_dir * e.delta.y * speed;
        }
    } else {
        motion.clear();
    }

    for e in scroll.read() {
        if ctrl {
            // Ctrl + scroll/two-finger-swipe = pan
            let (right_dir, up_dir) = camera_right_up(&cam);
            let speed = cam.distance * 0.008;
            cam.target -= right_dir * e.x * speed;
            cam.target += up_dir * e.y * speed;
        } else {
            cam.distance = (cam.distance * (1.0 - e.y * 0.1)).clamp(2.0, 200.0);
        }
    }
}

fn camera_right_up(cam: &OrbitCamera) -> (Vec3, Vec3) {
    let rot = Quat::from_rotation_y(cam.yaw) * Quat::from_rotation_x(-cam.pitch);
    (rot * Vec3::X, rot * Vec3::Y)
}

/// Left-drag mouse look + scroll zoom for the surface observer camera.
pub fn surface_look_input(
    cam_mode: Res<CameraMode>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion: EventReader<MouseMotion>,
    mut scroll: EventReader<MouseWheel>,
    mut surface_look: ResMut<SurfaceLook>,
    ui_nodes: Query<&Interaction, With<Node>>,
    slide_active: Res<SliderDragActive>,
) {
    if *cam_mode != CameraMode::SurfaceObserver {
        motion.clear();
        return;
    }
    let over_ui = ui_nodes.iter().any(|i| !matches!(i, Interaction::None));
    if over_ui || slide_active.0 {
        motion.clear();
        scroll.clear();
        return;
    }

    // Scroll / two-finger swipe → zoom (change FOV)
    for e in scroll.read() {
        let delta = match e.unit {
            MouseScrollUnit::Line  => e.y * 5.0,
            MouseScrollUnit::Pixel => e.y * 0.15,
        };
        surface_look.fov_deg = (surface_look.fov_deg - delta).clamp(10.0, 120.0);
    }

    if !mouse.pressed(MouseButton::Left) {
        motion.clear();
        return;
    }
    // Scale look sensitivity with FOV so dragging feels consistent at any zoom level.
    let sens = surface_look.fov_deg / 75.0 * 0.3;
    for e in motion.read() {
        surface_look.yaw_deg   += e.delta.x * sens;
        surface_look.pitch_deg -= e.delta.y * sens;
        surface_look.pitch_deg  = surface_look.pitch_deg.clamp(-89.0, 89.0);
        surface_look.track = SurfaceTrack::Free;
    }
}

/// Keyboard shortcuts for the surface observer camera.
pub fn surface_keyboard(
    cam_mode: Res<CameraMode>,
    keys: Res<ButtonInput<KeyCode>>,
    mut surface_look: ResMut<SurfaceLook>,
) {
    if *cam_mode != CameraMode::SurfaceObserver {
        return;
    }
    if keys.just_pressed(KeyCode::KeyN) {
        surface_look.yaw_deg = 0.0;
        surface_look.pitch_deg = 5.0;
        surface_look.track = SurfaceTrack::Free;
    }
    if keys.just_pressed(KeyCode::KeyE) {
        surface_look.yaw_deg = 90.0;
        surface_look.pitch_deg = 5.0;
        surface_look.track = SurfaceTrack::Free;
    }
    if keys.just_pressed(KeyCode::KeyS) {
        surface_look.yaw_deg = 180.0;
        surface_look.pitch_deg = 5.0;
        surface_look.track = SurfaceTrack::Free;
    }
    if keys.just_pressed(KeyCode::KeyW) {
        surface_look.yaw_deg = 270.0;
        surface_look.pitch_deg = 5.0;
        surface_look.track = SurfaceTrack::Free;
    }
    if keys.just_pressed(KeyCode::KeyZ) {
        surface_look.pitch_deg = 89.0;
        surface_look.track = SurfaceTrack::Free;
    }
    if keys.just_pressed(KeyCode::KeyT) {
        surface_look.track = SurfaceTrack::Sun;
    }
    if keys.just_pressed(KeyCode::KeyM) {
        surface_look.track = SurfaceTrack::Moon;
    }
}

/// Rebuild the world-space surface frame from Earth's current Bevy transform.
/// Must run after `sync_body_transforms`.
pub fn compute_surface_world_frame(
    bodies: Query<(&BodyMarker, &Transform)>,
    lat_deg: Res<ObserverLatDeg>,
    lon_deg: Res<ObserverLonDeg>,
    mut frame: ResMut<SurfaceWorldFrame>,
) {
    let Some((_, earth_t)) = bodies.iter().find(|(m, _)| m.0 == BodyId::Earth) else {
        return;
    };

    let lat = (lat_deg.0 as f32).to_radians();
    let lon = (lon_deg.0 as f32).to_radians();

    // Body-fixed direction toward observer (body-fixed +Z = north pole)
    let body_dir = Vec3::new(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin());

    // Zenith = rotate body-fixed direction by Earth's world rotation
    let zenith = earth_t.rotation * body_dir;

    // Geographic north pole in Bevy world space
    let earth_north = earth_t.rotation * Vec3::Z;

    // North on tangent plane
    let north_proj = earth_north - earth_north.dot(zenith) * zenith;
    let north = if north_proj.length_squared() > 1e-10 {
        north_proj.normalize()
    } else {
        // At pole: use prime-meridian direction
        let pm = earth_t.rotation * Vec3::X;
        let pm_proj = pm - pm.dot(zenith) * zenith;
        if pm_proj.length_squared() > 1e-10 {
            pm_proj.normalize()
        } else {
            Vec3::X
        }
    };

    let east = north.cross(zenith).normalize();

    // Position slightly outside the surface (1.002× radius)
    let earth_r = earth_t.scale.x;
    let position = earth_t.translation + zenith * (earth_r * 1.002);

    frame.position = position;
    frame.zenith = zenith;
    frame.north = north;
    frame.east = east;
    frame.earth_r = earth_r;
}

pub fn camera_keyboard(
    cam_mode: Res<CameraMode>,
    keys: Res<ButtonInput<KeyCode>>,
    mut cam: ResMut<OrbitCamera>,
) {
    // Only reset orbit camera when in orbit mode
    if *cam_mode == CameraMode::Orbit && keys.just_pressed(KeyCode::KeyR) {
        *cam = OrbitCamera::default();
    }
}

pub fn update_camera_transform(
    cam_mode: Res<CameraMode>,
    cam: Res<OrbitCamera>,
    surface_look: Res<SurfaceLook>,
    frame: Res<SurfaceWorldFrame>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    mut query: Query<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    const ORBIT_FOV: f32 = 25.0_f32 * std::f32::consts::PI / 180.0;

    match *cam_mode {
        CameraMode::Orbit => {
            let rotation = Quat::from_rotation_y(cam.yaw) * Quat::from_rotation_x(-cam.pitch);
            let offset = rotation * Vec3::new(0.0, 0.0, cam.distance);
            for (mut transform, mut proj) in query.iter_mut() {
                transform.translation = cam.target + offset;
                transform.rotation = rotation;
                if let Projection::Perspective(ref mut p) = *proj { p.fov = ORBIT_FOV; }
            }
        }
        CameraMode::SurfaceObserver => {
            if frame.earth_r < 1e-6 {
                return;
            }

            let state = &sim_state.0;

            let look_dir = match surface_look.track {
                SurfaceTrack::Free => {
                    let yaw = surface_look.yaw_deg.to_radians();
                    let pitch = surface_look.pitch_deg.to_radians();
                    (frame.north * pitch.cos() * yaw.cos()
                        + frame.east * pitch.cos() * yaw.sin()
                        + frame.zenith * pitch.sin())
                    .normalize()
                }
                SurfaceTrack::Sun => {
                    let sun_bevy = scale.ecliptic_to_bevy(state.sun.position_m);
                    (sun_bevy - frame.position).normalize_or_zero()
                }
                SurfaceTrack::Moon => {
                    let earth_bevy = scale.ecliptic_to_bevy(state.earth.position_m);
                    let moon_offset = state.moon.position_m - state.earth.position_m;
                    let moon_bevy = earth_bevy
                        + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);
                    (moon_bevy - frame.position).normalize_or_zero()
                }
            };

            if look_dir.length_squared() < 1e-10 {
                return;
            }

            let up = if look_dir.dot(frame.zenith).abs() > 0.99 {
                frame.north
            } else {
                frame.zenith
            };

            for (mut transform, mut proj) in query.iter_mut() {
                transform.translation = frame.position;
                transform.look_at(frame.position + look_dir, up);
                if let Projection::Perspective(ref mut p) = *proj {
                    p.fov = surface_look.fov_deg.to_radians();
                }
            }
        }
    }
}

/// Spawn N/E/S/W compass labels (hidden by default, shown in surface mode).
pub fn spawn_compass_labels(mut commands: Commands) {
    for dir in [CompassDir::N, CompassDir::E, CompassDir::S, CompassDir::W] {
        commands.spawn((
            Text::new(dir.label()),
            TextFont { font_size: 16.0, ..default() },
            TextColor(dir.color()),
            Node { position_type: PositionType::Absolute, ..default() },
            ZIndex(210),
            Visibility::Hidden,
            dir,
        ));
    }
}

/// Project N/E/S/W world-space directions to screen and position compass labels.
pub fn update_surface_compass(
    cam_mode: Res<CameraMode>,
    frame: Res<SurfaceWorldFrame>,
    camera_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut labels: Query<(&CompassDir, &mut Node, &mut Visibility)>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    if *cam_mode != CameraMode::SurfaceObserver || frame.earth_r < 1e-6 {
        for (_, _, mut v) in labels.iter_mut() { *v = Visibility::Hidden; }
        return;
    }
    let Ok((camera, cam_gt)) = camera_q.get_single() else { return };
    let Ok(window) = windows.get_single() else { return };
    let win_size = Vec2::new(window.width(), window.height());

    // Place labels 4× Earth radius ahead so they're well in front of near plane
    let dist = frame.earth_r * 4.0;
    let directions = [
        (CompassDir::N,  frame.north),
        (CompassDir::E,  frame.east),
        (CompassDir::S, -frame.north),
        (CompassDir::W, -frame.east),
    ];

    for (dir, world_dir) in directions {
        let world_pos = frame.position + world_dir * dist;
        let Ok(vp) = camera.world_to_viewport(cam_gt, world_pos) else {
            // behind camera
            for (d, _, mut v) in labels.iter_mut() {
                if *d == dir { *v = Visibility::Hidden; }
            }
            continue;
        };
        // Hide if outside viewport (with margin)
        const MARGIN: f32 = 30.0;
        if vp.x < MARGIN || vp.y < MARGIN
            || vp.x > win_size.x - MARGIN
            || vp.y > win_size.y - MARGIN
        {
            for (d, _, mut v) in labels.iter_mut() {
                if *d == dir { *v = Visibility::Hidden; }
            }
            continue;
        }
        for (d, mut node, mut v) in labels.iter_mut() {
            if *d == dir {
                node.left = Val::Px(vp.x - 6.0);
                node.top  = Val::Px(vp.y - 8.0);
                *v = Visibility::Inherited;
            }
        }
    }
}
