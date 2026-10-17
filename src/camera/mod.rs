use bevy::prelude::*;
use bevy::render::camera::PerspectiveProjection;

pub mod controller;
pub mod input;

use controller::{CameraMode, OrbitCamera, SurfaceLook, SurfaceWorldFrame};
use input::{
    camera_keyboard, compute_surface_world_frame, orbit_input, spawn_compass_labels,
    surface_keyboard, surface_look_input, update_camera_transform, update_surface_compass,
};
use crate::rendering::bodies::sync_body_transforms;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OrbitCamera>()
            .init_resource::<CameraMode>()
            .init_resource::<SurfaceLook>()
            .init_resource::<SurfaceWorldFrame>()
            .add_systems(Startup, (spawn_camera, spawn_compass_labels))
            .add_systems(
                Update,
                (orbit_input, surface_look_input, surface_keyboard, camera_keyboard,
                 update_camera_transform).chain(),
            )
            .add_systems(PostUpdate, update_surface_compass.after(compute_surface_world_frame))
            .add_systems(
                PostUpdate,
                compute_surface_world_frame.after(sync_body_transforms),
            );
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
