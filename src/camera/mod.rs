use bevy::prelude::*;
use bevy::render::camera::PerspectiveProjection;
use bevy::render::view::RenderLayers;

pub mod controller;
pub mod input;

use controller::{
    CameraFollowTarget, CameraMode, MainCamera, OrbitCamera, SurfaceLook,
    SurfaceWindowActive, SurfaceWindowEntity, SurfaceWorldFrame,
};
use input::{
    auto_zoom_on_follow, camera_keyboard, compute_surface_world_frame,
    disable_surface_window_tabbing, handle_surface_window_closed, manage_surface_window,
    orbit_input, spawn_compass_labels, surface_keyboard, surface_look_input,
    sync_camera_clip, sync_display_origin, sync_surface_camera_clip,
    update_camera_transform, update_follow_target, update_surface_camera_transform,
    update_surface_compass, SurfaceDragState,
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
            .init_resource::<SurfaceWindowActive>()
            .init_resource::<SurfaceWindowEntity>()
            .init_resource::<SurfaceDragState>()
            .add_systems(Startup, (spawn_camera, spawn_compass_labels))
            .add_systems(
                Update,
                sync_display_origin
                    .after(evaluate_model)
                    .before(sync_body_transforms),
            )
            // handle_surface_window_closed must run first so state is clean before
            // manage_surface_window tries to despawn entities.
            .add_systems(Update, handle_surface_window_closed)
            .add_systems(
                Update,
                (auto_zoom_on_follow, update_follow_target, orbit_input, sync_camera_clip,
                 sync_surface_camera_clip, surface_look_input, surface_keyboard, camera_keyboard,
                 update_camera_transform, update_surface_camera_transform, manage_surface_window)
                    .chain()
                    .after(sync_display_origin)
                    .after(handle_surface_window_closed),
            )
            // Non-send system for macOS tabbing — must be standalone (not chained).
            .add_systems(Update, disable_surface_window_tabbing)
            .add_systems(PostUpdate, update_surface_compass.after(compute_surface_world_frame))
            .add_systems(
                PostUpdate,
                compute_surface_world_frame.after(sync_body_transforms),
            );
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        MainCamera,
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 25.0_f32.to_radians(),
            ..default()
        }),
        Transform::from_xyz(10.0, 8.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y),
        RenderLayers::layer(0),
    ));
}
