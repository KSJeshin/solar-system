use bevy::prelude::*;

pub mod controls;
pub mod time;

use controls::{
    body_size_slider_interaction, camera_follow_button_system, camera_mode_button_system,
    control_panel_toggle, custom_dist_slider_interaction, dev_metrics_toggle_system,
    experiment_reset_button_system,
    experiment_slider_interaction, help_scroll_system, model_kind_button_system,
    moon_mode_button_system, moon_period_slider_interaction, observer_slider_interaction,
    profile_button_system, reset_button_system, save_load_button_system, scale_mode_button_system,
    spawn_control_panel, spawn_dev_metrics_overlay, spawn_surface_notification,
    surface_mode_button_system, surface_notification_system,
    tab_button_system, toggle_button_system,
    update_body_size_ui, update_camera_follow_ui, update_camera_mode_ui,
    update_control_panel_visibility, update_custom_dist_ui, update_custom_dist_row_visibility,
    update_dev_metrics,
    update_experiment_slider_ui,
    update_info_display, update_model_kind_ui, update_moon_period_row_visibility,
    update_moon_rotation_ui,
    update_observer_slider_ui, update_profile_ui, update_save_browser_ui, update_scale_mode_ui,
    update_surface_mode_ui, update_tab_display, update_toggle_buttons,
    ActiveControlTab, ControlPanelCollapsed, DevMetricsVisible, DraggingBodySlider,
    DraggingCustomDist, DraggingExperimentSlider, DraggingMoonPeriod, DraggingObserverSlider,
    SurfaceViewMessage,
};
use time::{
    bottom_panel_toggle, button_hover_system, clock_button_system,
    eclipse_jump_button_system, season_button_system,
    slider_interaction, spawn_time_ui, spawn_tooltip, tooltip_system,
    sync_orbit_panel_surface_visibility, update_bottom_panel_visibility, update_time_ui,
    rot_body_button_system, rot_degree_slider_interaction, update_rot_degree_ui,
    manage_surface_panel, surface_panel_toggle, update_surface_panel_visibility,
    surface_slider_interaction, update_surface_time_ui,
    surface_body_size_interaction, sync_body_size_button_text,
    BottomPanelCollapsed, DraggingTimeSlider, DraggingRotDegree, SelectedRotBody,
    SurfacePanelCollapsed, SurfacePanelEntities, DraggingSurfaceTimeSlider,
};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BottomPanelCollapsed>()
            .init_resource::<ControlPanelCollapsed>()
            .init_resource::<SurfaceViewMessage>()
            .init_resource::<DevMetricsVisible>()
            .init_resource::<ActiveControlTab>()
            .init_resource::<DraggingBodySlider>()
            .init_resource::<DraggingMoonPeriod>()
            .init_resource::<DraggingTimeSlider>()
            .init_resource::<SelectedRotBody>()
            .init_resource::<DraggingRotDegree>()
            .init_resource::<DraggingObserverSlider>()
            .init_resource::<DraggingCustomDist>()
            .init_resource::<DraggingExperimentSlider>()
            .init_resource::<SurfacePanelCollapsed>()
            .init_resource::<SurfacePanelEntities>()
            .init_resource::<DraggingSurfaceTimeSlider>()
            .add_systems(Startup, (spawn_time_ui, spawn_control_panel, spawn_tooltip,
                spawn_surface_notification, spawn_dev_metrics_overlay))
            .add_systems(
                Update,
                (
                    clock_button_system,
                    button_hover_system,
                    tooltip_system,
                    slider_interaction,
                    update_time_ui,
                    bottom_panel_toggle,
                    update_bottom_panel_visibility,
                    sync_orbit_panel_surface_visibility,
                    rot_body_button_system,
                    rot_degree_slider_interaction,
                    update_rot_degree_ui,
                    season_button_system,
                    eclipse_jump_button_system,
                ),
            )
            .add_systems(
                Update,
                (
                    control_panel_toggle,
                    update_control_panel_visibility,
                    tab_button_system,
                    update_tab_display,
                    toggle_button_system,
                    update_toggle_buttons,
                ),
            )
            .add_systems(
                Update,
                (
                    body_size_slider_interaction,
                    update_body_size_ui.after(body_size_slider_interaction),
                    moon_mode_button_system,
                    moon_period_slider_interaction,
                    update_moon_rotation_ui.after(moon_period_slider_interaction),
                    surface_mode_button_system,
                    update_surface_mode_ui,
                    model_kind_button_system,
                    update_model_kind_ui.after(model_kind_button_system),
                    update_info_display,
                ),
            )
            .add_systems(
                Update,
                (
                    camera_mode_button_system,
                    update_camera_mode_ui.after(camera_mode_button_system),
                    camera_follow_button_system,
                    update_camera_follow_ui.after(camera_follow_button_system),
                    observer_slider_interaction,
                    update_observer_slider_ui.after(observer_slider_interaction),
                    scale_mode_button_system,
                    update_scale_mode_ui.after(scale_mode_button_system),
                    custom_dist_slider_interaction,
                    update_custom_dist_ui.after(custom_dist_slider_interaction),
                    update_custom_dist_row_visibility.after(scale_mode_button_system),
                    update_moon_period_row_visibility.after(moon_mode_button_system),
                ),
            )
            .add_systems(
                Update,
                (
                    experiment_slider_interaction,
                    update_experiment_slider_ui.after(experiment_slider_interaction),
                    experiment_reset_button_system,
                    help_scroll_system,
                    reset_button_system,
                    update_save_browser_ui,
                ),
            )
            .add_systems(Update, save_load_button_system)
            .add_systems(Update, surface_notification_system)
            .add_systems(Update, (
                profile_button_system,
                update_profile_ui.after(profile_button_system),
                dev_metrics_toggle_system,
                update_dev_metrics,
            ))
            .add_systems(
                Update,
                manage_surface_panel
                    .after(crate::camera::input::manage_surface_window),
            )
            .add_systems(
                Update,
                (
                    surface_panel_toggle,
                    update_surface_panel_visibility.after(surface_panel_toggle),
                    surface_slider_interaction,
                    update_surface_time_ui,
                    surface_body_size_interaction,
                    sync_body_size_button_text.after(surface_body_size_interaction),
                ),
            );
    }
}
