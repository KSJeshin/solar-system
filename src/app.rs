use bevy::prelude::*;
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy_embedded_assets::{EmbeddedAssetPlugin, PluginMode};

use crate::astronomy::AstronomyPlugin;
use crate::bodies::BodiesPlugin;
use crate::camera::CameraPlugin;
use crate::core::CorePlugin;
use crate::experiment::ExperimentPlugin;
use crate::information::InformationPlugin;
use crate::learning::LearningPlugin;
use crate::observer::ObserverPlugin;
use crate::overlays::OverlayPlugin;
use crate::persistence::PersistencePlugin;
use crate::rendering::RenderingPlugin;
use crate::simulation::SimulationPlugin;
use crate::ui::UiPlugin;

pub fn run() {
    #[cfg(target_arch = "wasm32")]
    {
        // Route Rust panics to the browser console on WASM.
        std::panic::set_hook(Box::new(|info| {
            web_sys::console::error_1(&info.to_string().into());
        }));
    }

    let primary_window = {
        #[allow(unused_mut)]
        let mut win = Window {
            title: "Solar System Learning Simulator".into(),
            resizable: true,
            ..default()
        };
        #[cfg(target_arch = "wasm32")]
        {
            win.canvas = Some("#bevy-canvas".to_owned());
            win.fit_canvas_to_parent = true;
            win.prevent_default_event_handling = false;
        }
        win
    };

    let mut app = App::new();
    app.add_plugins(EmbeddedAssetPlugin { mode: PluginMode::ReplaceDefault })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(primary_window),
            ..default()
        }))
        .add_plugins(FrameTimeDiagnosticsPlugin)
        .add_plugins((
            CorePlugin,
            BodiesPlugin,
            AstronomyPlugin,
            SimulationPlugin,
            RenderingPlugin,
            OverlayPlugin,
            CameraPlugin,
            ObserverPlugin,
            LearningPlugin,
            ExperimentPlugin,
            InformationPlugin,
            UiPlugin,
            PersistencePlugin,
        ));

    // F11 fullscreen — native only; browser handles its own fullscreen key.
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(Update, toggle_fullscreen);

    app.run();
}

/// F11 toggles between windowed and borderless fullscreen (cross-platform).
fn toggle_fullscreen(
    keys: Res<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
) {
    if !keys.just_pressed(KeyCode::F11) { return; }
    let Ok(mut win) = windows.get_single_mut() else { return };
    win.mode = match win.mode {
        bevy::window::WindowMode::Windowed =>
            bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Current),
        _ => bevy::window::WindowMode::Windowed,
    };
}
