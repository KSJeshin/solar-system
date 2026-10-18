use bevy::prelude::*;
use bevy::render::camera::PerspectiveProjection;

pub mod controller;
pub mod input;

use controller::{CameraFollowTarget, CameraMode, OrbitCamera, SurfaceLook, SurfaceWorldFrame};
use input::{
    auto_zoom_on_follow, camera_keyboard, compute_surface_world_frame, orbit_input,
    spawn_compass_labels, surface_keyboard, surface_look_input, sync_camera_clip,
    sync_display_origin, update_camera_transform, update_follow_target, update_surface_compass,
};
use crate::rendering::bodies::sync_body_transforms;
use crate::simulation::state::evaluate_model;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OrbitCamera>()
            .init_resource::<CameraMode>()
            .init_resource::<CameraFollowTarget>()
            .init_resource::<SurfaceLook>()
            .init_resource::<SurfaceWorldFrame>()
            .add_systems(Startup, (spawn_camera, spawn_compass_labels))
            // sync_display_origin must run after evaluate_model (fresh sim state) and
            // before sync_body_transforms + camera chain (all use ecliptic_to_bevy).
            // Registered here so the camera chain's .after() below can reference it.
            .add_systems(
                Update,
                sync_display_origin
                    .after(evaluate_model)
                    .before(sync_body_transforms),
            )
            .add_systems(
                Update,
                (auto_zoom_on_follow, update_follow_target, orbit_input, sync_camera_clip,
                 surface_look_input, surface_keyboard, camera_keyboard,
                 update_camera_transform)
                    .chain()
                    .after(sync_display_origin),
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
            fov: 25.0_f32.to_radians(),
            ..default()
        }),
        Transform::from_xyz(10.0, 8.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
