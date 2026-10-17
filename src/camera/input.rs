use bevy::{
    input::mouse::{MouseMotion, MouseWheel},
    prelude::*,
};
use super::controller::OrbitCamera;
use crate::simulation::{OrbitFreezeActive, SliderDragActive};

pub fn orbit_input(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut motion: EventReader<MouseMotion>,
    mut scroll: EventReader<MouseWheel>,
    mut cam: ResMut<OrbitCamera>,
    mut freeze: ResMut<OrbitFreezeActive>,
    ui_nodes: Query<&Interaction, With<Node>>,
    slide_active: Res<SliderDragActive>,
) {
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

pub fn camera_keyboard(keys: Res<ButtonInput<KeyCode>>, mut cam: ResMut<OrbitCamera>) {
    if keys.just_pressed(KeyCode::KeyR) {
        *cam = OrbitCamera::default();
    }
}

pub fn update_camera_transform(
    cam: Res<OrbitCamera>,
    mut query: Query<&mut Transform, With<Camera3d>>,
) {
    let rotation = Quat::from_rotation_y(cam.yaw) * Quat::from_rotation_x(-cam.pitch);
    let offset = rotation * Vec3::new(0.0, 0.0, cam.distance);
    for mut transform in query.iter_mut() {
        transform.translation = cam.target + offset;
        // Set rotation directly from the orbit quaternion — correct for all pitch values
        // including over-the-top (look_at with Vec3::Y becomes degenerate past ±90°).
        transform.rotation = rotation;
    }
}
