use bevy::{
    input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel},
    prelude::*,
    render::view::RenderLayers,
    window::{PrimaryWindow, WindowClosed},
};
#[cfg(not(target_arch = "wasm32"))]
use bevy::{render::camera::RenderTarget, window::WindowRef};
use super::controller::{
    CameraFollowTarget, CompassDir, MainCamera, OrbitCamera,
    SurfaceCamera, SurfaceLook, SurfaceTrack, SurfaceWindowActive, SurfaceWindowEntity,
    SurfaceWorldFrame,
};
use crate::astronomy::model::body_state::BodyId;
use crate::observer::LocalSky;
use crate::rendering::bodies::BodyMarker;
use crate::rendering::orientation::{ObserverLatDeg, ObserverLonDeg};
use crate::rendering::scale::{DisplayScaleMode, ScaleConfig};
use crate::simulation::{OrbitFreezeActive, SliderDragActive};
use crate::simulation::clock::MasterClock;
use crate::simulation::state::CurrentSimState;

/// Tracks whether the user is currently left-drag panning in the surface window.
/// Pauses simulation while dragging so the view stabilises during pan.
#[derive(Resource, Default)]
pub struct SurfaceDragState {
    was_playing: bool,
    active: bool,
}

/// Shift the Bevy world origin to the followed body every frame.
/// The followed body sits at (0,0,0), maximising f32 precision near the focal point.
/// When follow is Free the origin stays at Vec3::ZERO (behaviour unchanged).
pub fn sync_display_origin(
    follow: Res<CameraFollowTarget>,
    sim_state: Res<CurrentSimState>,
    mut scale: ResMut<ScaleConfig>,
) {
    let s = &sim_state.0;
    let new_origin = match *follow {
        CameraFollowTarget::Free  => Vec3::ZERO,
        CameraFollowTarget::Sun   => scale.ecliptic_raw(s.sun.position_m),
        CameraFollowTarget::Earth => scale.ecliptic_raw(s.earth.position_m),
        CameraFollowTarget::Moon  => {
            let earth_raw   = scale.ecliptic_raw(s.earth.position_m);
            let moon_offset = s.moon.position_m - s.earth.position_m;
            earth_raw + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor)
        }
        // Use the EMB's true heliocentric raw position (no moon_distance_factor).
        // The exaggerated Earth-EMB offset was causing the camera target to oscillate
        // at ~0.012 Bevy units with the Moon's 27-day period, making the orbit ring
        // appear wavy at tight zoom. The orbit ring is stable in world space; the camera
        // must also be stable. The displayed EMB marker sits ~0.012 Bevy units from centre
        // (the exaggerated Earth-EMB distance), which is correct for this view.
        CameraFollowTarget::Emb   => scale.ecliptic_raw(s.emb_position_m),
    };
    scale.display_origin = new_origin;
}

/// Adjust the main orbit camera's perspective near/far clip planes to match zoom distance.
pub fn sync_camera_clip(
    scale_mode: Res<DisplayScaleMode>,
    cam: Res<OrbitCamera>,
    mut query: Query<&mut Projection, With<MainCamera>>,
) {
    for mut proj in query.iter_mut() {
        if let Projection::Perspective(ref mut p) = *proj {
            match *scale_mode {
                DisplayScaleMode::True => {
                    p.near = (cam.distance * 0.01).max(1e-6);
                    p.far  = (cam.distance * 5000.0).max(25.0);
                }
                _ => {
                    p.near = 0.1;
                    p.far  = 1000.0;
                }
            }
        }
    }
}

/// Adjust the surface camera's clip planes based on scale mode.
pub fn sync_surface_camera_clip(
    surface_active: Res<SurfaceWindowActive>,
    scale_mode: Res<DisplayScaleMode>,
    scale: Res<ScaleConfig>,
    mut query: Query<&mut Projection, With<SurfaceCamera>>,
) {
    if !surface_active.0 { return; }
    for mut proj in query.iter_mut() {
        if let Projection::Perspective(ref mut p) = *proj {
            match *scale_mode {
                DisplayScaleMode::True => {
                    p.near = (scale.earth_radius * 0.001).max(1e-6);
                    p.far  = 20.0;
                }
                _ => {
                    p.near = 0.001;
                    p.far  = 1200.0; // must exceed SKY_R (1000) in observer scene
                }
            }
        }
    }
}

/// When the follow target changes in True scale mode, snap zoom to show the body
/// at a comfortable size (~1/4 of the 25° FOV). User is then free to zoom in/out.
pub fn auto_zoom_on_follow(
    follow: Res<CameraFollowTarget>,
    scale_mode: Res<DisplayScaleMode>,
    scale: Res<ScaleConfig>,
    mut cam: ResMut<OrbitCamera>,
) {
    if !follow.is_changed() { return; }
    if *scale_mode != DisplayScaleMode::True { return; }
    if *follow == CameraFollowTarget::Free { return; }

    let radius = match *follow {
        CameraFollowTarget::Sun   => scale.sun_radius,
        CameraFollowTarget::Earth => scale.earth_radius,
        CameraFollowTarget::Moon  => scale.moon_radius,
        CameraFollowTarget::Emb   => scale.earth_radius,
        CameraFollowTarget::Free  => unreachable!(),
    };
    // 15× radius → body subtends ~7.6° = ~30% of the 25° FOV width
    cam.distance = radius * 15.0;
}

pub fn orbit_input(
    surface_active: Res<SurfaceWindowActive>,
    follow: Res<CameraFollowTarget>,
    scale_mode: Res<DisplayScaleMode>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut motion: EventReader<MouseMotion>,
    mut scroll: EventReader<MouseWheel>,
    mut cam: ResMut<OrbitCamera>,
    mut freeze: ResMut<OrbitFreezeActive>,
    ui_nodes: Query<&Interaction, With<Node>>,
    slide_active: Res<SliderDragActive>,
    primary_window: Query<&Window, With<PrimaryWindow>>,
) {
    // When surface window is open, only process input if the primary window has focus
    if surface_active.0 {
        let focused = primary_window.get_single().map(|w| w.focused).unwrap_or(false);
        if !focused {
            motion.clear();
            scroll.clear();
            return;
        }
    }

    let over_ui = ui_nodes.iter().any(|i| !matches!(i, Interaction::None));
    if over_ui || slide_active.0 {
        motion.clear();
        scroll.clear();
        freeze.0 = false;
        return;
    }

    // Pan is disabled when following a body — the target is locked to the body each frame.
    let pan_allowed = *follow == CameraFollowTarget::Free;

    let left = mouse.pressed(MouseButton::Left);
    let right = mouse.pressed(MouseButton::Right);
    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);

    // Freeze simulation during any camera manipulation: orbit, pan, or zoom.
    freeze.0 = left || right || !scroll.is_empty();

    if left {
        for e in motion.read() {
            if ctrl && pan_allowed {
                // Ctrl + left drag = pan (matches macOS three-finger drag + Ctrl)
                let (right_dir, up_dir) = camera_right_up(&cam);
                let speed = cam.distance * 0.0012;
                cam.target -= right_dir * e.delta.x * speed;
                cam.target += up_dir * e.delta.y * speed;
            } else if !ctrl {
                // Orbit
                cam.yaw   -= e.delta.x * 0.005;
                cam.pitch += e.delta.y * 0.005;
            }
        }
    } else if right && pan_allowed {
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
        if ctrl && pan_allowed {
            // Ctrl + scroll/two-finger-swipe = pan
            let (right_dir, up_dir) = camera_right_up(&cam);
            let speed = cam.distance * 0.008;
            cam.target -= right_dir * e.x * speed;
            cam.target += up_dir * e.y * speed;
        } else {
            let emb = *follow == CameraFollowTarget::Emb;
            let (d_min, d_max) = match *scale_mode {
                DisplayScaleMode::True => (if emb { 0.005 } else { 0.00005_f32 }, 1200.0_f32),
                _                     => (if emb { 1.5   } else { 0.5_f32      }, 200.0_f32),
            };
            cam.distance = (cam.distance * (1.0 - e.y * 0.1)).clamp(d_min, d_max);
        }
    }
}

/// Lock the orbit-camera target to the followed body's rendered position each frame.
pub fn update_follow_target(
    follow: Res<CameraFollowTarget>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    mut cam: ResMut<OrbitCamera>,
) {
    if *follow == CameraFollowTarget::Free { return; }
    let s = &sim_state.0;
    let earth_b = scale.ecliptic_to_bevy(s.earth.position_m);
    let moon_offset = s.moon.position_m - s.earth.position_m;
    let moon_b = earth_b + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);

    let emb_offset = s.emb_position_m - s.earth.position_m;
    let emb_b = earth_b + scale.ecliptic_offset_to_bevy(emb_offset, scale.moon_distance_factor);
    cam.target = match *follow {
        CameraFollowTarget::Sun   => Vec3::ZERO,
        CameraFollowTarget::Earth => earth_b,
        CameraFollowTarget::Moon  => moon_b,
        CameraFollowTarget::Emb   => emb_b,
        CameraFollowTarget::Free  => unreachable!(),
    };
}

fn camera_right_up(cam: &OrbitCamera) -> (Vec3, Vec3) {
    let rot = Quat::from_rotation_y(cam.yaw) * Quat::from_rotation_x(-cam.pitch);
    (rot * Vec3::X, rot * Vec3::Y)
}

/// Left-drag mouse look + scroll zoom for the surface observer camera (second window).
/// Left-drag also freezes simulation time so the view stabilises while panning.
pub fn surface_look_input(
    surface_active: Res<SurfaceWindowActive>,
    surface_ent: Res<SurfaceWindowEntity>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion: EventReader<MouseMotion>,
    mut scroll: EventReader<MouseWheel>,
    mut surface_look: ResMut<SurfaceLook>,
    ui_nodes: Query<&Interaction, With<Node>>,
    slide_active: Res<SliderDragActive>,
    all_windows: Query<&Window>,
    mut clock: ResMut<MasterClock>,
    mut drag_state: ResMut<SurfaceDragState>,
) {
    if !surface_active.0 {
        motion.clear();
        if drag_state.active {
            clock.playing = drag_state.was_playing;
            drag_state.active = false;
        }
        return;
    }
    // Only process if the surface window (or primary window on WASM) has focus.
    let focused = if let Some(win_entity) = surface_ent.window {
        all_windows.get(win_entity).map(|w| w.focused).unwrap_or(false)
    } else {
        true // WASM: surface view is in the primary window, always treat as focused
    };
    if !focused {
        motion.clear();
        scroll.clear();
        if drag_state.active {
            clock.playing = drag_state.was_playing;
            drag_state.active = false;
        }
        return;
    }

    let over_ui = ui_nodes.iter().any(|i| !matches!(i, Interaction::None));
    if over_ui || slide_active.0 {
        motion.clear();
        scroll.clear();
        return;
    }

    // Freeze time on left-drag start, restore on release.
    if mouse.just_pressed(MouseButton::Left) && !drag_state.active {
        drag_state.was_playing = clock.playing;
        drag_state.active = true;
        clock.playing = false;
    }
    if mouse.just_released(MouseButton::Left) && drag_state.active {
        clock.playing = drag_state.was_playing;
        drag_state.active = false;
    }

    // Scroll / two-finger swipe → zoom (multiplicative so each click is a constant ratio).
    for e in scroll.read() {
        let lines = match e.unit {
            MouseScrollUnit::Line  => e.y,
            MouseScrollUnit::Pixel => e.y / 20.0,
        };
        surface_look.fov_deg = (surface_look.fov_deg * (-lines * 0.15).exp()).clamp(1.0, 44.7);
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
        surface_look.pitch_deg  = surface_look.pitch_deg.clamp(0.0, 180.0);
        surface_look.track = SurfaceTrack::Free;
    }
}

/// Keyboard shortcuts for the surface observer camera (second window).
pub fn surface_keyboard(
    surface_active: Res<SurfaceWindowActive>,
    keys: Res<ButtonInput<KeyCode>>,
    mut surface_look: ResMut<SurfaceLook>,
) {
    if !surface_active.0 {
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
        surface_look.pitch_deg = 90.0;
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
/// The frame drives both update_surface_camera_transform and the horizon ring (Appendix A.1)
/// and daily arc projections (Appendix A.3) when those are implemented.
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

    // TODO (Appendix A.6): raise to 1.005× radius to prevent near-plane clipping at grazing angles.
    let earth_r = earth_t.scale.x;
    let position = earth_t.translation + zenith * (earth_r * 1.002);

    frame.position = position;
    frame.zenith = zenith;
    frame.north = north;
    frame.east = east;
    frame.earth_r = earth_r;
}

pub fn camera_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut cam: ResMut<OrbitCamera>,
) {
    if keys.just_pressed(KeyCode::KeyR) {
        *cam = OrbitCamera::default();
    }
}

pub fn update_camera_transform(
    cam: Res<OrbitCamera>,
    mut query: Query<(&mut Transform, &mut Projection), With<MainCamera>>,
) {
    const ORBIT_FOV: f32 = 25.0_f32 * std::f32::consts::PI / 180.0;
    let rotation = Quat::from_rotation_y(cam.yaw) * Quat::from_rotation_x(-cam.pitch);
    let offset = rotation * Vec3::new(0.0, 0.0, cam.distance);
    for (mut transform, mut proj) in query.iter_mut() {
        transform.translation = cam.target + offset;
        transform.rotation = rotation;
        if let Projection::Perspective(ref mut p) = *proj { p.fov = ORBIT_FOV; }
    }
}

/// Update the surface observer camera in the second window.
///
/// Direction-only design: camera is always at the world origin (Vec3::ZERO) and only rotates.
/// The observer scene (sky dome, ground disc, Sun disc, Moon sphere) is built around origin
/// using unit-direction vectors from LocalSky — no world-space distance or scale involved.
/// Observer frame convention: X = East, Y = Up (zenith), Z = -North.
pub fn update_surface_camera_transform(
    surface_active: Res<SurfaceWindowActive>,
    sky: Res<LocalSky>,
    mut surface_look: ResMut<SurfaceLook>,
    mut query: Query<(&mut Transform, &mut Projection), With<SurfaceCamera>>,
) {
    if !surface_active.0 { return; }

    // Derive yaw/pitch from tracked body direction, writing back so Free mode
    // can inherit the last tracked angle when the user switches to manual.
    let (yaw_deg, pitch_deg) = match surface_look.track {
        SurfaceTrack::Free => (surface_look.yaw_deg, surface_look.pitch_deg),
        SurfaceTrack::Sun => {
            let d = sky.sun.dir;
            let p = d.y.asin().to_degrees();
            let y = d.x.atan2(-d.z).to_degrees().rem_euclid(360.0);
            surface_look.pitch_deg = p;
            surface_look.yaw_deg = y;
            (y, p)
        }
        SurfaceTrack::Moon => {
            let d = sky.moon.dir;
            let p = d.y.asin().to_degrees();
            let y = d.x.atan2(-d.z).to_degrees().rem_euclid(360.0);
            surface_look.pitch_deg = p;
            surface_look.yaw_deg = y;
            (y, p)
        }
    };

    // Gimbal flip: when pitch > 90° (looking past zenith), map to an equivalent
    // sub-90° pitch on the opposite azimuth so the camera doesn't flip upside-down.
    //   pitch=0°   → horizon,  pitch=90°  → zenith
    //   pitch=135° → 45° elevation on the opposite side (yaw+180°)
    //   pitch=180° → opposite horizon (yaw+180°)
    let (eff_yaw_deg, eff_pitch_deg) = if pitch_deg > 90.0 {
        (yaw_deg + 180.0, 180.0 - pitch_deg)
    } else {
        (yaw_deg, pitch_deg)
    };
    let rotation = Quat::from_rotation_y(-eff_yaw_deg.to_radians())
        * Quat::from_rotation_x(eff_pitch_deg.to_radians());

    for (mut transform, mut proj) in query.iter_mut() {
        transform.translation = Vec3::ZERO;
        transform.rotation = rotation;
        if let Projection::Perspective(ref mut p) = *proj {
            p.fov = surface_look.fov_deg.to_radians();
        }
    }
}

/// Native: spawn/despawn a second OS window + surface camera based on SurfaceWindowActive.
/// Uses Local<bool> rather than is_changed() to avoid a same-tick miss when the UI button
/// system and this system run in the same Update with no explicit ordering between them.
#[cfg(not(target_arch = "wasm32"))]
pub fn manage_surface_window(
    surface_active: Res<SurfaceWindowActive>,
    mut commands: Commands,
    mut surface_ent: ResMut<SurfaceWindowEntity>,
    mut last_active: Local<bool>,
) {
    if surface_active.0 == *last_active { return; }
    *last_active = surface_active.0;

    if surface_active.0 {
        let win = commands.spawn(Window {
            title: "Surface Observer".into(),
            resolution: bevy::window::WindowResolution::new(800.0, 600.0),
            ..default()
        }).id();

        use bevy::render::camera::PerspectiveProjection as PPersp;
        let cam = commands.spawn((
            SurfaceCamera,
            Camera3d::default(),
            Projection::Perspective(PPersp {
                fov: 35.0_f32.to_radians(),
                near: 1e-5,
                far: 2000.0,
                ..default()
            }),
            Camera {
                target: RenderTarget::Window(WindowRef::Entity(win)),
                ..default()
            },
            Transform::default(),
            RenderLayers::layer(1),
        )).id();

        surface_ent.window = Some(win);
        surface_ent.camera = Some(cam);
    } else {
        if let Some(win) = surface_ent.window.take() {
            commands.entity(win).try_despawn();
        }
        if let Some(cam) = surface_ent.camera.take() {
            commands.entity(cam).try_despawn();
        }
    }
}

/// WASM: overlay the surface view in the primary canvas.
///
/// Render order:
///   MainCamera    (order 0, layer 0): renders orbit scene (covered, not visible to user)
///   SurfaceCamera (order 1, layer 1, clear=BLACK): clears → draws sky → draws UI on top
///
/// No TargetCamera on UI nodes → Bevy routes them to the highest-order camera (SurfaceCamera).
/// Both panels (surface bottom + side control) render through SurfaceCamera on top of sky.
#[cfg(target_arch = "wasm32")]
pub fn manage_surface_window(
    surface_active: Res<SurfaceWindowActive>,
    mut commands: Commands,
    mut surface_ent: ResMut<SurfaceWindowEntity>,
    mut last_active: Local<bool>,
) {
    if surface_active.0 == *last_active { return; }
    *last_active = surface_active.0;

    if surface_active.0 {
        use bevy::render::camera::{ClearColorConfig, PerspectiveProjection as PPersp};
        let cam = commands.spawn((
            SurfaceCamera,
            Camera3d::default(),
            Projection::Perspective(PPersp {
                fov: 35.0_f32.to_radians(),
                near: 1e-5,
                far: 2000.0,
                ..default()
            }),
            Camera {
                order: 1,
                clear_color: ClearColorConfig::Custom(Color::BLACK),
                ..default()
            },
            Transform::default(),
            RenderLayers::layer(1),
        )).id();
        surface_ent.camera = Some(cam);
    } else {
        if let Some(cam) = surface_ent.camera.take() {
            commands.entity(cam).try_despawn();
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

/// N/E/S/W compass labels — kept hidden since the main window is always in orbit mode.
/// Bevy UI nodes (Text + Node) only render in the primary window, not the surface OS window.
/// TODO (Appendix A.1): replace these UI-node labels with a rendered 3-D horizon ring that
/// lives in world space (or a screen-space canvas in the surface window) so they appear
/// correctly in the second OS window alongside the sky view.
pub fn update_surface_compass(mut labels: Query<&mut Visibility, With<CompassDir>>) {
    for mut v in labels.iter_mut() { *v = Visibility::Hidden; }
}

/// When the user closes the surface observer window manually, sync state back.
pub fn handle_surface_window_closed(
    mut events: EventReader<WindowClosed>,
    mut surface_active: ResMut<SurfaceWindowActive>,
    mut surface_ent: ResMut<SurfaceWindowEntity>,
    mut commands: Commands,
) {
    for event in events.read() {
        if Some(event.window) == surface_ent.window {
            surface_ent.window = None;
            if let Some(cam) = surface_ent.camera.take() {
                commands.entity(cam).try_despawn();
            }
            surface_active.0 = false;
        }
    }
}

/// Prevent macOS from grouping the surface observer window as a tab of the main window.
/// Polls each frame until the underlying winit window is available, then sets a unique
/// tabbing identifier so macOS keeps it as a separate free-floating window.
pub fn disable_surface_window_tabbing(
    surface_ent: Res<SurfaceWindowEntity>,
    surface_active: Res<SurfaceWindowActive>,
    winit_windows: NonSend<bevy::winit::WinitWindows>,
    mut applied: Local<bool>,
) {
    if !surface_active.0 {
        *applied = false;
        return;
    }
    if *applied { return; }
    let Some(win_entity) = surface_ent.window else { return };
    let Some(winit_win) = winit_windows.get_window(win_entity) else { return };

    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::WindowExtMacOS;
        winit_win.set_tabbing_identifier("solar-surface-observer");
    }
    let _ = winit_win; // suppress unused-var warning on non-macOS

    *applied = true;
}
