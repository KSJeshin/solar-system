use bevy::prelude::*;

pub mod bodies;
pub mod lighting;
pub mod orientation;
pub mod overlays;
pub mod scale;

use bodies::{spawn_bodies, spawn_labels, sync_body_transforms, update_labels, LabelsVisible};
use lighting::setup_lighting;
use orientation::{
    configure_orientation_gizmos, draw_orientation_widget, spawn_orientation_labels,
    BodyLinesVisible, EquatorVisible, InertialRefVisible, ObserverLatDeg, ObserverLonDeg,
    ObserverVisible, OrientationBgGizmos, OrientationGizmos, OrientationVisible, OrbitsVisible,
    RightPanelPx, RotationAxesVisible, SunRaysVisible, TerminatorVisible,
};
use overlays::{
    draw_equators, draw_inertial_ref, draw_observer, draw_orbit_trails, draw_rotation_axes,
    draw_sun_rays, draw_terminator,
};
use scale::{BodySizeMultipliers, ScaleConfig};

pub struct RenderingPlugin;

impl Plugin for RenderingPlugin {
    fn build(&self, app: &mut App) {
        app.init_gizmo_group::<OrientationGizmos>()
            .init_gizmo_group::<OrientationBgGizmos>()
            .init_resource::<ScaleConfig>()
            .init_resource::<BodySizeMultipliers>()
            .init_resource::<LabelsVisible>()
            .init_resource::<OrientationVisible>()
            .init_resource::<OrbitsVisible>()
            .init_resource::<RotationAxesVisible>()
            .init_resource::<EquatorVisible>()
            .init_resource::<BodyLinesVisible>()
            .init_resource::<TerminatorVisible>()
            .init_resource::<InertialRefVisible>()
            .init_resource::<SunRaysVisible>()
            .init_resource::<ObserverVisible>()
            .init_resource::<ObserverLatDeg>()
            .init_resource::<ObserverLonDeg>()
            .init_resource::<RightPanelPx>()
            .add_systems(
                Startup,
                (
                    setup_lighting,
                    spawn_bodies,
                    spawn_labels,
                    spawn_orientation_labels,
                    configure_orientation_gizmos,
                ),
            )
            .add_systems(Update, (sync_body_transforms, update_labels))
            .add_systems(
                PostUpdate,
                (
                    draw_orientation_widget,
                    draw_orbit_trails,
                    draw_rotation_axes,
                    draw_equators,
                    draw_terminator,
                    draw_inertial_ref,
                    draw_sun_rays,
                    draw_observer,
                ),
            );
    }
}
