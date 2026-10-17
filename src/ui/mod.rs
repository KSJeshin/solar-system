use bevy::prelude::*;

pub mod controls;
pub mod time;

use controls::{
    body_size_slider_interaction, control_panel_toggle, spawn_control_panel, tab_button_system,
    toggle_button_system, update_body_size_ui, update_control_panel_visibility, update_tab_display,
    update_toggle_buttons, ActiveControlTab, ControlPanelCollapsed, DraggingBodySlider,
};
use time::{
    bottom_panel_toggle, button_hover_system, clock_button_system, slider_interaction,
    spawn_time_ui, spawn_tooltip, tooltip_system, update_bottom_panel_visibility, update_time_ui,
    BottomPanelCollapsed, DraggingTimeSlider,
};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BottomPanelCollapsed>()
            .init_resource::<ControlPanelCollapsed>()
            .init_resource::<ActiveControlTab>()
            .init_resource::<DraggingBodySlider>()
            .init_resource::<DraggingTimeSlider>()
            .add_systems(Startup, (spawn_time_ui, spawn_control_panel, spawn_tooltip))
            .add_systems(
                Update,
                (
                    // Time panel
                    clock_button_system,
                    button_hover_system,
                    tooltip_system,
                    slider_interaction,
                    update_time_ui,
                    bottom_panel_toggle,
                    update_bottom_panel_visibility,
                    // Control panel
                    control_panel_toggle,
                    update_control_panel_visibility,
                    tab_button_system,
                    update_tab_display,
                    toggle_button_system,
                    update_toggle_buttons,
                    body_size_slider_interaction,
                    update_body_size_ui.after(body_size_slider_interaction),
                ),
            );
    }
}
