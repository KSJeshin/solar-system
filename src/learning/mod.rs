use bevy::prelude::*;

pub mod scenario;
pub mod catalog;
pub mod controller;

pub use scenario::{ScenarioCmd, ScenarioController, ScenarioRegistry};
pub use controller::{
    spawn_learn_tab_content, LearnActiveTitle, LearnNavButton, LearnStepCounter, LearnStepText,
    ScenarioListButton,
};

pub struct LearningPlugin;

impl Plugin for LearningPlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<ScenarioCmd>()
            .init_resource::<ScenarioController>()
            .insert_resource(ScenarioRegistry {
                scenarios: catalog::build_catalog(),
            })
            .add_systems(Update, controller::apply_scenario_cmd)
            .add_systems(Update, controller::learn_scenario_button_system)
            .add_systems(Update, controller::learn_nav_button_system)
            .add_systems(Update, controller::update_learn_ui);
    }
}
