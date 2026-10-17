use bevy::prelude::*;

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
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Solar System Learning Simulator".into(),
                ..default()
            }),
            ..default()
        }))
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
        ))
        .run();
}
