use bevy::prelude::*;
use bevy::render::camera::PerspectiveProjection;

pub mod controller;
pub mod input;

use controller::OrbitCamera;
use input::{camera_keyboard, orbit_input, update_camera_transform};

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OrbitCamera>()
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, (orbit_input, camera_keyboard, update_camera_transform).chain());
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            // Narrow FOV (25°) to minimise perspective distortion of sphere meshes
            // at screen corners. Default 45° causes visible elliptical flattening.
            fov: 25.0_f32.to_radians(),
            ..default()
        }),
        Transform::from_xyz(10.0, 8.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
