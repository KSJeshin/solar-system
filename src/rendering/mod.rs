use bevy::prelude::*;

pub mod bodies;
pub mod lighting;
pub mod moon_phase;
pub mod orientation;
pub mod overlays;
pub mod performance;
pub mod scale;

use bodies::{spawn_bodies, spawn_labels, sync_body_transforms, sync_earth_texture, sync_surface_mode, update_labels, LabelsVisible, SurfaceMode};
use lighting::{setup_lighting, sync_sun_light};
use crate::camera::input::sync_display_origin;
use moon_phase::{
    spawn_moon_phase_overlay, sync_moon_phase_camera, sync_sun_phase_layers,
    MoonPhaseSeeThrough, MoonPhaseVisible,
};
use orientation::{
    spawn_orb_overlay, sync_orb_mini_camera, sync_orbit_plane_deps, update_orb_overlay_position,
    BarycentreVisible, BodyLinesVisible, DateLineVisible,
    EarthEqPlaneVisible, EclipticPlaneVisible,
    EclipseShadowsVisible, EquatorVisible, GeoGridVisible, HorizonVisible, InertialRefVisible,
    LunarNodesVisible, MonthLabelsVisible, MoonPathVisible, ObserverLatDeg, ObserverLonDeg,
    ObserverVisible, OrientationVisible, OrbitsAutoEnabled,
    OrbitsVisible, RightPanelPx, RotationAxesVisible, SunPathVisible, SunRaysVisible,
    TerminatorVisible, TropicsLatLinesVisible, UtcMeridianVisible,
};
use overlays::{
    accumulate_barycentre_trail, configure_path_overlay_gizmos, configure_surface_view_gizmos,
    draw_barycentre, draw_body_paths,
    draw_earth_eq_plane, draw_equators, draw_geo_grid, draw_horizon, draw_inertial_ref,
    draw_lunar_nodes, draw_moon_orbit_surface, draw_observer, draw_orbit_trails,
    draw_rotation_axes, draw_sun_rays, draw_terminator, draw_tropic_circles, draw_utc_dateline,
    manage_emb_mode, spawn_cardinal_labels, spawn_month_labels, spawn_plane_meshes, spawn_shadow_cones,
    update_cardinal_labels, update_ecliptic_plane_mesh, update_emb_label, update_lunar_node_plane_mesh,
    update_month_labels, update_shadow_cone_transforms, BarycentreTrailData,
    EmbModeActive, EmbModeSnapshot, PathOverlayGizmos, SurfaceViewGizmos,
};
use scale::{BodySizeMultipliers, CustomMoonDistFactor, DisplayScaleMode, ScaleConfig, sync_scale_config};
pub use performance::{GizmoSegments, PerformanceProfile};
use performance::sync_gizmo_segments;

pub struct RenderingPlugin;

impl Plugin for RenderingPlugin {
    fn build(&self, app: &mut App) {
        app.init_gizmo_group::<SurfaceViewGizmos>()
            .init_gizmo_group::<PathOverlayGizmos>()
            .init_resource::<PerformanceProfile>()
            .init_resource::<GizmoSegments>()
            .init_resource::<ScaleConfig>()
            .init_resource::<DisplayScaleMode>()
            .init_resource::<CustomMoonDistFactor>()
            .init_resource::<BodySizeMultipliers>()
            .init_resource::<LabelsVisible>()
            .init_resource::<SurfaceMode>()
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
            .init_resource::<TropicsLatLinesVisible>()
            .init_resource::<GeoGridVisible>()
            .init_resource::<UtcMeridianVisible>()
            .init_resource::<DateLineVisible>()
            .init_resource::<EclipticPlaneVisible>()
            .init_resource::<EarthEqPlaneVisible>()
            .init_resource::<LunarNodesVisible>()
            .init_resource::<OrbitsAutoEnabled>()
            .init_resource::<HorizonVisible>()
            .init_resource::<SunPathVisible>()
            .init_resource::<MoonPathVisible>()
            .init_resource::<MonthLabelsVisible>()
            .init_resource::<EclipseShadowsVisible>()
            .init_resource::<MoonPhaseVisible>()
            .init_resource::<MoonPhaseSeeThrough>()
            .init_resource::<BarycentreVisible>()
            .init_resource::<BarycentreTrailData>()
            .init_resource::<EmbModeActive>()
            .init_resource::<EmbModeSnapshot>()
            .add_systems(
                Startup,
                (
                    setup_lighting,
                    spawn_bodies,
                    spawn_labels,
                    spawn_orb_overlay,
                    spawn_moon_phase_overlay,
                    configure_surface_view_gizmos,
                    configure_path_overlay_gizmos,
                    spawn_month_labels,
                    spawn_cardinal_labels,
                    spawn_shadow_cones,
                    spawn_plane_meshes,
                ),
            )
            .add_systems(Update, sync_gizmo_segments)
            .add_systems(Update, sync_scale_config.before(sync_body_transforms))
            .add_systems(Update, manage_emb_mode)
            .add_systems(Update, sync_orbit_plane_deps)
            .add_systems(Update, update_orb_overlay_position)
            .add_systems(Update, sync_sun_phase_layers)
            // sync_body_transforms must run after sync_display_origin so body positions and the
            // floating origin are always derived from the same evaluate_model output.
            .add_systems(Update, (sync_body_transforms, sync_sun_light, update_labels, sync_surface_mode,
                sync_earth_texture,
                update_shadow_cone_transforms, update_ecliptic_plane_mesh, update_lunar_node_plane_mesh)
                .after(sync_display_origin))
            .add_systems(Update, accumulate_barycentre_trail.after(sync_display_origin))
            .add_systems(
                PostUpdate,
                (
                    sync_orb_mini_camera,
                    sync_moon_phase_camera,
                    draw_orbit_trails,
                    draw_rotation_axes,
                    draw_equators,
                    draw_terminator,
                    draw_inertial_ref,
                    draw_sun_rays,
                    draw_observer,
                    draw_tropic_circles,
                    draw_geo_grid,
                    draw_utc_dateline,
                    draw_earth_eq_plane,
                    draw_lunar_nodes,
                    draw_horizon,
                    draw_body_paths,
                    update_month_labels,
                    update_cardinal_labels,
                    draw_moon_orbit_surface,
                    draw_barycentre,
                ),
            )
            .add_systems(PostUpdate, update_emb_label);
    }
}
